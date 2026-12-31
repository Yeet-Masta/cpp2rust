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
pub fn ppoll_0(
    mut fds: Ptr<libcc2rs::Pollfd>,
    mut count: ::libc::nfds_t,
    mut time: Ptr<libcc2rs::Timespec>,
    mut set: Ptr<__sigset_t_struct>,
) -> i32 {
    return libcc2rs::c_ppoll(
        ((fds).clone()),
        (count),
        ((time).clone()),
        (((!((set).is_null())) as i32) != 0).then_some(
            (if !(set).is_null() {
                (array_elem!(set, __val, 0).read())
            } else {
                0_u64
            }),
        ),
    );
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_1 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct __atomic_wide_counter {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl __atomic_wide_counter {
    pub fn __value64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_1> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct __pthread_cond_s {
    #[offset(0)]
    #[byte_size(8)]
    pub __wseq: __atomic_wide_counter,
    #[offset(8)]
    #[byte_size(8)]
    pub __g1_start: __atomic_wide_counter,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_refs: Box<[u32]>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_size: Box<[u32]>,
    #[offset(32)]
    pub __g1_orig_size: u32,
    #[offset(36)]
    pub __wrefs: u32,
    #[offset(40)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_signals: Box<[u32]>,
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
pub struct anon_2 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_2 {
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
    pub __sigaction_handler: anon_2,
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
    pub static __cpp2rust_actions_3: Value<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>> =
        Rc::new(RefCell::new(
            (0..65)
                .map(|_| FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::null())
                .collect::<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>>(),
        ));
);
pub fn __cpp2rust_set_info_4(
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
pub fn __cpp2rust_handle_info_5(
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
        __cpp2rust_set_info_4(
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
            __cpp2rust_actions_3.with(|rc| rc.borrow()[__idx0].clone())
        })
        .call(sig, (info.as_pointer()), AnyPtr::default())
    });
}
pub fn sigemptyset_6(mut set: Ptr<__sigset_t_struct>) -> i32 {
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
pub fn sigaddset_7(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if ((sig < 1) || (sig > 64) || (sig == 32) || (sig == 33)) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    {
        array_elem!(set, __val, 0).with_mut(|__v| *__v = *__v | (1_u64 << (sig - 1)))
    };
    return 0;
}
pub fn pthread_sigmask_8(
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
        ({ sigemptyset_6((old).clone()) });
        array_elem!(old, __val, 0).write(mask);
    }
    return (*error.borrow());
}
pub fn sigprocmask_9(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let mut error: i32 = ({ pthread_sigmask_8(how, (set).clone(), (old).clone()) });
    if (error != 0) {
        libcc2rs::cpp2rust_errno().write(error);
        return -1_i32;
    }
    return 0;
}
pub fn sigtimedwait_10(
    mut set: Ptr<__sigset_t_struct>,
    mut info: Ptr<siginfo_t_struct>,
    mut time: Ptr<libcc2rs::Timespec>,
) -> i32 {
    if ((!(time).is_null())
        && ((time.with(|__s| __s.tv_sec) < (0 as ::libc::time_t))
            || (time.with(|__s| __s.tv_nsec) < 0_i64)
            || (time.with(|__s| __s.tv_nsec) >= 1000000000_i64)))
    {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    let f: Value<Box<[i64]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i64).collect::<Box<[i64]>>()));
    let mut sig: i32 = {
        let mut __tmp_0 = { (array_elem!(set, __val, 0).read()) };
        let mut __tmp_1 = {
            (if !(time).is_null() {
                time.with(|__s| __s.tv_sec)
            } else {
                (-1_i32 as ::libc::time_t)
            } as i64)
        };
        let mut __tmp_2 = {
            if !(time).is_null() {
                time.with(|__s| __s.tv_nsec)
            } else {
                0_i64
            }
        };
        let mut __tmp_3 = { f.decay() };
        let (__fields, __signal) = libcc2rs::without_foreign_turn(|| {
            libcc2rs::wait_for_signal_info((__tmp_0), (__tmp_1), (__tmp_2))
        });
        for (__i, __field) in __fields.into_iter().enumerate() {
            (__tmp_3).offset(__i).write(__field);
        }
        __signal
    };
    if ((sig > 0) && (!(info).is_null())) {
        ({
            __cpp2rust_set_info_4(
                (info).clone(),
                sig,
                { ((*f.borrow())[(0) as usize] as i32) },
                { ((*f.borrow())[(1) as usize] as i32) },
                { ((*f.borrow())[(2) as usize] as i32) },
                { ((*f.borrow())[(3) as usize] as u32) },
                { ((*f.borrow())[(4) as usize] as i32) },
                { (*f.borrow())[(5) as usize] },
                { ((*f.borrow())[(6) as usize] as i32) },
                { ((*f.borrow())[(7) as usize] as u64) },
            )
        });
    }
    return sig;
}
pub fn sigwaitinfo_11(mut set: Ptr<__sigset_t_struct>, mut info: Ptr<siginfo_t_struct>) -> i32 {
    return ({ sigtimedwait_10(set, info, Ptr::<libcc2rs::Timespec>::null()) });
}
pub fn sigqueue_12(mut pid: i32, mut sig: i32, value: sigval) -> i32 {
    let value: Value<sigval> = Rc::new(RefCell::new(value));
    return {
        let mut __tmp_4 = { ((sigval::sival_ptr(value.as_pointer()).read()).to_int() as u64) };
        libcc2rs::without_foreign_turn(|| libcc2rs::queue_signal((pid), (sig), (__tmp_4)))
    };
}
pub fn sigaction_13(mut sig: i32, mut act: Ptr<sigaction>, mut old: Ptr<sigaction>) -> i32 {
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
            __cpp2rust_actions_3.with(|rc| rc.borrow()[__idx0].clone())
        });
    }
    if ((!(act).is_null()) && ((act.with(|__s| __s.sa_flags) & 4) != 0)) {
        if ((sig > 0) && (sig < 65)) {
            (*__cpp2rust_actions_3.with(Value::clone).borrow_mut())[(sig) as usize] =
                (anon_2::sa_sigaction(field_ptr!(act, __sigaction_handler)).read());
        }
        libcc2rs::set_siginfo_handler(
            (FnPtr::<fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>::new(
                __cpp2rust_handle_info_5,
            )),
        );
    } else if !(act).is_null() {
        handler = (anon_2::sa_handler(field_ptr!(act, __sigaction_handler)).read());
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
        ({ sigemptyset_6((field_ptr!(old, sa_mask))) });
        array_elem!(field_ptr!(old, sa_mask), __val, 0).write({ (*mask.borrow()) });
        if (((*flags.borrow()) & 4) != 0) {
            anon_2::sa_sigaction(field_ptr!(old, __sigaction_handler)).write((previous).clone());
            return 0;
        }
        anon_2::sa_handler(field_ptr!(old, __sigaction_handler)).write((handler).clone());
    }
    return 0;
}
pub fn pselect_14(
    mut count: i32,
    mut in_: Ptr<CFdSet>,
    mut out: Ptr<CFdSet>,
    mut except: Ptr<CFdSet>,
    mut time: Ptr<libcc2rs::Timespec>,
    mut set: Ptr<__sigset_t_struct>,
) -> i32 {
    return libcc2rs::c_pselect(
        (count),
        [((in_).clone()), ((out).clone()), ((except).clone())],
        ((time).clone()),
        (((!((set).is_null())) as i32) != 0).then_some(
            (if !(set).is_null() {
                (array_elem!(set, __val, 0).read())
            } else {
                0_u64
            }),
        ),
    );
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct signalfd_siginfo {
    #[offset(0)]
    pub ssi_signo: u32,
    #[offset(4)]
    pub ssi_errno: i32,
    #[offset(8)]
    pub ssi_code: i32,
    #[offset(12)]
    pub ssi_pid: u32,
    #[offset(16)]
    pub ssi_uid: u32,
    #[offset(20)]
    pub ssi_fd: i32,
    #[offset(24)]
    pub ssi_tid: u32,
    #[offset(28)]
    pub ssi_band: u32,
    #[offset(32)]
    pub ssi_overrun: u32,
    #[offset(36)]
    pub ssi_trapno: u32,
    #[offset(40)]
    pub ssi_status: i32,
    #[offset(44)]
    pub ssi_int: i32,
    #[offset(48)]
    pub ssi_ptr: u64,
    #[offset(56)]
    pub ssi_utime: u64,
    #[offset(64)]
    pub ssi_stime: u64,
    #[offset(72)]
    pub ssi_addr: u64,
    #[offset(80)]
    pub ssi_addr_lsb: u16,
    #[offset(82)]
    pub __pad2: u16,
    #[offset(84)]
    pub ssi_syscall: i32,
    #[offset(88)]
    pub ssi_call_addr: u64,
    #[offset(96)]
    pub ssi_arch: u32,
    #[offset(100)]
    #[byte_size(28)]
    #[array_len(28)]
    pub __pad: Box<[u8]>,
}
pub fn signalfd_15(mut fd: i32, mut set: Ptr<__sigset_t_struct>, mut flags: i32) -> i32 {
    return {
        let mut __tmp_5 = { (array_elem!(set, __val, 0).read()) };
        libcc2rs::with_foreign_errno(|| libcc2rs::new_signalfd((fd), (__tmp_5), (flags)))
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct msghdr {
    #[offset(0)]
    #[byte_size(8)]
    pub msg_name: AnyPtr,
    #[offset(8)]
    pub msg_namelen: libc::socklen_t,
    #[offset(16)]
    #[byte_size(8)]
    pub msg_iov: Ptr<libcc2rs::Iovec>,
    #[offset(24)]
    pub msg_iovlen: usize,
    #[offset(32)]
    #[byte_size(8)]
    pub msg_control: AnyPtr,
    #[offset(40)]
    pub msg_controllen: usize,
    #[offset(48)]
    pub msg_flags: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cmsghdr {
    #[offset(0)]
    pub cmsg_len: usize,
    #[offset(8)]
    pub cmsg_level: i32,
    #[offset(12)]
    pub cmsg_type: i32,
    #[offset(16)]
    #[byte_size(0)]
    #[array_len(0)]
    pub __cmsg_data: Box<[u8]>,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct linger {
    #[offset(0)]
    pub l_onoff: i32,
    #[offset(4)]
    pub l_linger: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct mmsghdr {
    #[offset(0)]
    #[byte_size(56)]
    pub msg_hdr: msghdr,
    #[offset(56)]
    pub msg_len: u32,
}
pub fn waitid_16(
    mut type_: u32,
    mut id: u32,
    mut info: Ptr<siginfo_t_struct>,
    mut options: i32,
) -> i32 {
    let fields: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i32; 5])));
    let mut result: i32 = {
        let mut __tmp_6 = { (type_ as i32) };
        let mut __tmp_7 = { fields.decay() };
        let (__fields, __result) =
            libcc2rs::without_foreign_turn(|| libcc2rs::wait_for_child((__tmp_6), (id), (options)));
        for (__i, __field) in __fields.into_iter().enumerate() {
            (__tmp_7).offset(__i).write(__field);
        }
        __result
    };
    if ((result == 0) && (!(info).is_null())) {
        field!(info, si_signo).write({ (*fields.borrow())[(0) as usize] });
        field!(info, si_errno).write(0);
        field!(info, si_code).write({ (*fields.borrow())[(1) as usize] });
        field!(info, si_pid).write({ (*fields.borrow())[(2) as usize] });
        field!(info, si_uid).write({ ((*fields.borrow())[(3) as usize] as ::libc::uid_t) });
        field!(info, si_status).write({ (*fields.borrow())[(4) as usize] });
    }
    return result;
}
libcc2rs::shared_static!(
    pub static count_17: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn on_signal_18(mut s: i32) {
    {
        let __rhs = ::std::hint::black_box(s);
        let __access = ::libcc2rs::VolatileAccess::new();
        count_17.with(|rc| *rc.borrow_mut() += __rhs)
    };
}
libcc2rs::shared_static!(
    pub static object_19: Value<i32> = Rc::new(RefCell::new(7));
);
pub fn on_info_20(mut s: i32, mut i: Ptr<siginfo_t_struct>, mut c: AnyPtr) {
    {
        let __rhs = ::std::hint::black_box(
            if ({ (sigval::sival_ptr(field_ptr!(i, si_value)).read()) } == {
                (object_19.with(|v| v.as_pointer())).to_any()
            }) {
                ((sigval::sival_ptr(field_ptr!(i, si_value)).read())
                    .reinterpret_cast::<i32>()
                    .read())
            } else {
                -1_i32
            },
        );
        let __access = ::libcc2rs::VolatileAccess::new();
        count_17.with(|rc| *rc.borrow_mut() = __rhs)
    };
}
pub fn queued_21() {
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    let old: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    ({ sigemptyset_6((set.as_pointer())) });
    ({ sigaddset_7((set.as_pointer()), 10) });
    ({ sigaddset_7((set.as_pointer()), ({ __libc_current_sigrtmin_foreign() })) });
    ({ sigprocmask_9(0, (set.as_pointer()), (old.as_pointer())) });
    let i: Value<siginfo_t_struct> = <Value<siginfo_t_struct>>::default();
    let v: Value<sigval> = <Value<sigval>>::default();
    sigval::sival_int(v.as_pointer()).write(42);
    printf!(
        b"%d\n",
        ({
            sigqueue_12(
                ::std::process::id() as i32,
                ({ __libc_current_sigrtmin_foreign() }),
                { (*v.borrow()).clone() },
            )
        })
    );
    sigval::sival_int(v.as_pointer()).write(43);
    ({
        sigqueue_12(
            ::std::process::id() as i32,
            ({ __libc_current_sigrtmin_foreign() }),
            { (*v.borrow()).clone() },
        )
    });
    let mut r: i32 = ({ sigwaitinfo_11((set.as_pointer()), (i.as_pointer())) });
    printf!(
        b"%d %d %d %d\n",
        ((r == ({ __libc_current_sigrtmin_foreign() })) as i32),
        (sigval::sival_int(field_ptr!(i.as_pointer(), si_value)).read()),
        (({ (*i.borrow()).si_code } == (-1_i32)) as i32),
        (({ (*i.borrow()).si_pid } == ::std::process::id() as i32) as i32)
    );
    let t: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Timespec = Default::default();
            __record.tv_sec = (1 as ::libc::time_t);
            __record
        }),
    ));
    r = ({ sigtimedwait_10((set.as_pointer()), (i.as_pointer()), (t.as_pointer())) });
    printf!(
        b"%d %d\n",
        ((r == ({ __libc_current_sigrtmin_foreign() })) as i32),
        (sigval::sival_int(field_ptr!(i.as_pointer(), si_value)).read())
    );
    (*t.borrow_mut()).tv_sec = (0 as ::libc::time_t);
    r = ({ sigtimedwait_10((set.as_pointer()), (i.as_pointer()), (t.as_pointer())) });
    printf!(
        b"%d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EAGAIN) as i32)
    );
    libcc2rs::send_signal((::std::process::id() as i32), (10));
    r = ({
        sigtimedwait_10(
            (set.as_pointer()),
            Ptr::<siginfo_t_struct>::null(),
            (t.as_pointer()),
        )
    });
    printf!(b"%d\n", ((r == 10) as i32));
    let a: Value<sigaction> = Rc::new(RefCell::new(sigaction {
        __sigaction_handler: {
            let __u: Value<anon_2> =
                Rc::new(RefCell::new(<anon_2 as ZeroInitialization>::zero_init()));
            anon_2::sa_handler(__u.as_pointer()).write(FnPtr::<fn(i32)>::null());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: FnPtr::<fn()>::null(),
    }));
    anon_2::sa_sigaction(field_ptr!(a.as_pointer(), __sigaction_handler)).write(FnPtr::<
        fn(i32, Ptr<siginfo_t_struct>, AnyPtr),
    >::new(
        on_info_20
    ));
    (*a.borrow_mut()).sa_flags = 4;
    ({ sigaction_13(12, (a.as_pointer()), Ptr::<sigaction>::null()) });
    sigval::sival_ptr(v.as_pointer()).write((object_19.with(|v| v.as_pointer())).to_any());
    ({ sigqueue_12(::std::process::id() as i32, 12, { (*v.borrow()).clone() }) });
    printf!(
        b"pointer %d\n",
        (::libcc2rs::VolatileAccess::new().get({ count_17.with(|rc| *rc.borrow()) }) as i32)
    );
    ({ sigprocmask_9(2, (old.as_pointer()), Ptr::<__sigset_t_struct>::null()) });
}
pub fn atomically_22() {
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    let none: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    ({ sigemptyset_6((none.as_pointer())) });
    ({ sigemptyset_6((set.as_pointer())) });
    ({ sigaddset_7((set.as_pointer()), 10) });
    ({ sigprocmask_9(0, (set.as_pointer()), Ptr::<__sigset_t_struct>::null()) });
    let a: Value<sigaction> = Rc::new(RefCell::new(sigaction {
        __sigaction_handler: {
            let __u: Value<anon_2> =
                Rc::new(RefCell::new(<anon_2 as ZeroInitialization>::zero_init()));
            anon_2::sa_handler(__u.as_pointer()).write(FnPtr::<fn(i32)>::null());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: FnPtr::<fn()>::null(),
    }));
    anon_2::sa_handler(field_ptr!(a.as_pointer(), __sigaction_handler))
        .write(FnPtr::<fn(i32)>::new(on_signal_18));
    ({ sigaction_13(10, (a.as_pointer()), Ptr::<sigaction>::null()) });
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        count_17.with(|rc| *rc.borrow_mut() = 0)
    };
    libcc2rs::send_signal((::std::process::id() as i32), (10));
    let t: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Timespec = Default::default();
            __record.tv_sec = (5 as ::libc::time_t);
            __record
        }),
    ));
    let mut r: i32 = ({
        ppoll_0(
            Ptr::<libcc2rs::Pollfd>::null(),
            (0 as ::libc::nfds_t),
            (t.as_pointer()),
            (none.as_pointer()),
        )
    });
    printf!(
        b"ppoll %d %d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EINTR) as i32),
        ((::libcc2rs::VolatileAccess::new().get({ count_17.with(|rc| *rc.borrow()) }) == 10)
            as i32)
    );
    libcc2rs::send_signal((::std::process::id() as i32), (10));
    r = ({
        pselect_14(
            0,
            Ptr::<CFdSet>::null(),
            Ptr::<CFdSet>::null(),
            Ptr::<CFdSet>::null(),
            Ptr::<libcc2rs::Timespec>::null(),
            (none.as_pointer()),
        )
    });
    printf!(
        b"pselect %d %d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EINTR) as i32),
        ((::libcc2rs::VolatileAccess::new().get({ count_17.with(|rc| *rc.borrow()) }) == (2 * 10))
            as i32)
    );
    let p: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut __tmp_8 = { p.decay() };
        match nix::unistd::pipe() {
            Ok((__r, __w)) => {
                (__tmp_8).write(FdRegistry::register(__r));
                elem!((__tmp_8), 1).write(FdRegistry::register(__w));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    libcc2rs::c_write(
        ({ (*p.borrow())[(1) as usize] }),
        ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
        (1_usize),
    );
    let s: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_9 = { (s.as_pointer()).to_any() };
        (__tmp_9).memset((0) as u8, (128usize));
        ((__tmp_9).clone())
    };
    {
        let mut __tmp_10 = { (*p.borrow())[(0) as usize] };
        (s.as_pointer()).with_mut(|__s| __s.set((__tmp_10)));
    };
    r = ({
        pselect_14(
            { ((*p.borrow())[(0) as usize] + 1) },
            (s.as_pointer()),
            Ptr::<CFdSet>::null(),
            Ptr::<CFdSet>::null(),
            (t.as_pointer()),
            Ptr::<__sigset_t_struct>::null(),
        )
    });
    printf!(
        b"pselect %d %d %zu\n",
        r,
        (({
            let mut __tmp_11 = { (*p.borrow())[(0) as usize] };
            if (s.as_pointer()).with(|__s| __s.isset((__tmp_11))) {
                1
            } else {
                0
            }
        } != 0) as i32),
        128usize
    );
    let f: Value<Box<[libcc2rs::Pollfd]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Pollfd = Default::default();
            __record.fd = (*p.borrow())[(0) as usize];
            __record.events = 1_i16;
            __record
        }),
        ({
            let mut __record: libcc2rs::Pollfd = Default::default();
            __record.fd = -1_i32;
            __record.events = 1_i16;
            __record
        }),
    ])));
    r = ({
        ppoll_0(
            f.decay(),
            (2 as ::libc::nfds_t),
            Ptr::<libcc2rs::Timespec>::null(),
            Ptr::<__sigset_t_struct>::null(),
        )
    });
    printf!(
        b"ppoll %d %d %d\n",
        r,
        ((({ (*f.borrow())[(0) as usize].revents } as i32) == 1) as i32),
        ({ (*f.borrow())[(1) as usize].revents } as i32)
    );
    let mut e: i32 = ({ signalfd_15(-1_i32, (set.as_pointer()), (524288_i32)) });
    libcc2rs::send_signal((::std::process::id() as i32), (10));
    let si: Value<signalfd_siginfo> = <Value<signalfd_siginfo>>::default();
    let mut n: isize = libcc2rs::c_read((e), ((si.as_pointer()).to_any()), (128usize));
    printf!(
        b"signalfd %zd %d %d\n",
        n,
        (({ (*si.borrow()).ssi_signo } == 10_u32) as i32),
        (({ (*si.borrow()).ssi_pid } == ((::std::process::id() as i32) as u32)) as i32)
    );
    FdRegistry::close((e));
}
pub fn children_23() {
    let mut p: i32 = libcc2rs::c_fork();
    if (p == 0) {
        libcc2rs::cpp2rust_quick_exit((9));
    }
    let i: Value<siginfo_t_struct> = <Value<siginfo_t_struct>>::default();
    let mut r: i32 = ({ waitid_16((1_u32), (p as u32), (i.as_pointer()), (4 | 16777216)) });
    printf!(
        b"waitid %d %d %d %d %d\n",
        r,
        (({ (*i.borrow()).si_pid } == p) as i32),
        { (*i.borrow()).si_status },
        (({ (*i.borrow()).si_code } == (1_i32)) as i32),
        (({ (*i.borrow()).si_signo } == 17) as i32)
    );
    r = ({ waitid_16((0_u32), 0_u32, (i.as_pointer()), 4) });
    printf!(
        b"waitid %d %d\n",
        r,
        (({ (*i.borrow()).si_pid } == p) as i32)
    );
    r = ({ waitid_16((0_u32), 0_u32, (i.as_pointer()), 4) });
    printf!(
        b"waitid %d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::ECHILD) as i32)
    );
}
pub fn descriptors_24() {
    libcc2rs::cpp2rust_errno().write(0);
    let mut r: i32 = FdRegistry::close((500));
    printf!(
        b"%d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EBADF) as i32)
    );
    libcc2rs::cpp2rust_errno().write(0);
    r = libcc2rs::c_fcntl((-1_i32), (1), &Box::<[VaArg]>::from([]));
    printf!(
        b"%d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EBADF) as i32)
    );
    let mut saved: i32 = libcc2rs::c_dup((0));
    FdRegistry::close((0));
    let mut fd: i32 = libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        (Ptr::<i8>::from_string_literal(b"/dev/null")),
        (::libc::O_RDONLY),
        &Box::<[VaArg]>::from([]),
    );
    printf!(b"lowest %d\n", fd);
    let c: Value<i8> = Rc::new(RefCell::new(0_i8));
    printf!(
        b"%zd\n",
        libcc2rs::c_read((0), ((c.as_pointer()).to_any()), (1_usize))
    );
    libcc2rs::c_dup2((saved), (0));
    FdRegistry::close((saved));
    let mut s: i32 = libcc2rs::c_socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    let t: Value<libcc2rs::Timeval> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Timeval = Default::default();
            __record.tv_usec = 20000_i64;
            __record
        }),
    ));
    printf!(
        b"%d\n",
        libcc2rs::c_setsockopt(
            (s),
            (libc::SOL_SOCKET),
            (20),
            ((t.as_pointer()).to_any()),
            (16usize as libc::socklen_t)
        )
    );
    let l: Value<linger> = Rc::new(RefCell::new(linger {
        l_onoff: 1,
        l_linger: 3,
    }));
    let m: Value<linger> = <Value<linger>>::default();
    libcc2rs::c_setsockopt(
        (s),
        (libc::SOL_SOCKET),
        (13),
        ((l.as_pointer()).to_any()),
        (8usize as libc::socklen_t),
    );
    let n: Value<libc::socklen_t> = Rc::new(RefCell::new((8usize as libc::socklen_t)));
    libcc2rs::c_getsockopt(
        (s),
        (libc::SOL_SOCKET),
        (13),
        ((m.as_pointer()).to_any()),
        (n.as_pointer()),
    );
    printf!(
        b"%d %d %u\n",
        { (*m.borrow()).l_onoff },
        { (*m.borrow()).l_linger },
        (*n.borrow())
    );
    let type_: Value<i32> = Rc::new(RefCell::new(0_i32));
    (*n.borrow_mut()) = (::std::mem::size_of::<i32>() as libc::socklen_t);
    libcc2rs::c_getsockopt(
        (s),
        (libc::SOL_SOCKET),
        (3),
        ((type_.as_pointer()).to_any()),
        (n.as_pointer()),
    );
    printf!(b"%d\n", (((*type_.borrow()) == libc::SOCK_STREAM) as i32));
    FdRegistry::close((s));
}
pub fn kill_main_25(mut a: AnyPtr) -> AnyPtr {
    libcc2rs::c_usleep((20000_u32));
    libcc2rs::send_signal((::std::process::id() as i32), (10));
    libcc2rs::c_usleep((20000_u32));
    libcc2rs::c_write(
        (a.reinterpret_cast::<i32>().read()),
        ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
        (1_usize),
    );
    return (AnyPtr::default());
}
pub fn restarted_26(mut flags: i32) {
    let a: Value<sigaction> = Rc::new(RefCell::new(sigaction {
        __sigaction_handler: {
            let __u: Value<anon_2> =
                Rc::new(RefCell::new(<anon_2 as ZeroInitialization>::zero_init()));
            anon_2::sa_handler(__u.as_pointer()).write(FnPtr::<fn(i32)>::null());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: FnPtr::<fn()>::null(),
    }));
    anon_2::sa_handler(field_ptr!(a.as_pointer(), __sigaction_handler))
        .write(FnPtr::<fn(i32)>::new(on_signal_18));
    (*a.borrow_mut()).sa_flags = flags;
    ({ sigaction_13(10, (a.as_pointer()), Ptr::<sigaction>::null()) });
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        count_17.with(|rc| *rc.borrow_mut() = 0)
    };
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    ({ sigemptyset_6((set.as_pointer())) });
    ({ sigaddset_7((set.as_pointer()), 10) });
    let s: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    libcc2rs::c_socketpair((1), (libc::SOCK_STREAM), (0), (s.decay()));
    ({ sigprocmask_9(0, (set.as_pointer()), Ptr::<__sigset_t_struct>::null()) });
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(kill_main_25)),
        ((s.decay().offset(1)).to_any()),
    );
    ({ sigprocmask_9(1, (set.as_pointer()), Ptr::<__sigset_t_struct>::null()) });
    let c: Value<i8> = Rc::new(RefCell::new(0_i8));
    let mut n: isize = libcc2rs::c_read(
        ({ (*s.borrow())[(0) as usize] }),
        ((c.as_pointer()).to_any()),
        (1_usize),
    );
    printf!(
        b"read %zd %d %d\n",
        n,
        if (n < 0_isize) {
            (((libcc2rs::cpp2rust_errno().read()) == libc::EINTR) as i32)
        } else {
            ((*c.borrow()) as i32)
        },
        ((::libcc2rs::VolatileAccess::new().get({ count_17.with(|rc| *rc.borrow()) }) == 10)
            as i32)
    );
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    FdRegistry::close(({ (*s.borrow())[(0) as usize] }));
    FdRegistry::close(({ (*s.borrow())[(1) as usize] }));
}
libcc2rs::shared_static!(
    pub static m_27: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static cond_28: Value<PthreadCond> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static ready_29: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn kill_later_30(mut a: AnyPtr) -> AnyPtr {
    libcc2rs::c_usleep((20000_u32));
    libcc2rs::send_signal((::std::process::id() as i32), (10));
    libcc2rs::c_usleep((30000_u32));
    libcc2rs::c_pthread_mutex_lock((m_27.with(|v| v.as_pointer())));
    printf!(
        b"during wait %d\n",
        ((::libcc2rs::VolatileAccess::new().get({ count_17.with(|rc| *rc.borrow()) }) == 10)
            as i32)
    );
    ready_29.with(|rc| *rc.borrow_mut() = 1);
    libcc2rs::c_pthread_cond_signal((cond_28.with(|v| v.as_pointer())));
    libcc2rs::c_pthread_mutex_unlock((m_27.with(|v| v.as_pointer())));
    return (AnyPtr::default());
}
pub fn waiting_31() {
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    ({ sigemptyset_6((set.as_pointer())) });
    ({ sigaddset_7((set.as_pointer()), 10) });
    ({ sigprocmask_9(0, (set.as_pointer()), Ptr::<__sigset_t_struct>::null()) });
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(kill_later_30)),
        (AnyPtr::default()),
    );
    ({ sigprocmask_9(1, (set.as_pointer()), Ptr::<__sigset_t_struct>::null()) });
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        count_17.with(|rc| *rc.borrow_mut() = 0)
    };
    libcc2rs::c_pthread_mutex_lock((m_27.with(|v| v.as_pointer())));
    'loop_: while !(ready_29.with(|rc| *rc.borrow()) != 0) {
        libcc2rs::c_pthread_cond_wait(
            (cond_28.with(|v| v.as_pointer())),
            (m_27.with(|v| v.as_pointer())),
        );
    }
    libcc2rs::c_pthread_mutex_unlock((m_27.with(|v| v.as_pointer())));
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    0;
    ({ queued_21() });
    ({ atomically_22() });
    ({ children_23() });
    ({ descriptors_24() });
    ({ restarted_26(0) });
    ({ restarted_26(268435456) });
    ({ waiting_31() });
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(cmsghdr);
libcc2rs::foreign_struct!(signalfd_siginfo);
libcc2rs::foreign_struct!(linger);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_1);
::libcc2rs::foreign_function!(__libc_current_sigrtmin_foreign = __libc_current_sigrtmin() -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_actions_3.with(|_| ());
    let _ = count_17.with(|_| ());
    let _ = object_19.with(|_| ());
    let _ = m_27.with(|_| ());
    let _ = cond_28.with(|_| ());
    let _ = ready_29.with(|_| ());
}
