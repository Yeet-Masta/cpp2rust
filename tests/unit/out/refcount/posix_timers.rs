extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(8)]
    pub _function: FnPtr<fn(sigval)>,
    #[offset(8)]
    #[byte_size(8)]
    pub _attribute: Ptr<PthreadAttr>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct anon_0 {
    #[offset(0)]
    pub _tid: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub _sigev_thread: anon_1,
    #[offset(24)]
    #[byte_size(24)]
    #[array_len(6)]
    pub _pad: Box<[i32]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct sigevent {
    #[offset(0)]
    #[byte_size(8)]
    pub sigev_value: sigval,
    #[offset(8)]
    pub sigev_signo: i32,
    #[offset(12)]
    pub sigev_notify: i32,
    #[offset(16)]
    #[byte_size(48)]
    pub _sigev_un: anon_0,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __cpp2rust_timer_event {
    #[offset(0)]
    #[byte_size(8)]
    pub function: FnPtr<fn(sigval)>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: sigval,
}
pub fn __cpp2rust_run_timer_2(mut arg: AnyPtr) {
    let mut event: Ptr<__cpp2rust_timer_event> = arg.reinterpret_cast::<__cpp2rust_timer_event>();
    ({
        field!(event, function)
            .cloned()
            .call(field!(event, value).cloned())
    });
}
pub fn timer_create_3(mut clock: i32, mut event: Ptr<sigevent>, mut timer: Ptr<AnyPtr>) -> i32 {
    let mut id: i64 = 0_i64;
    if ((!(event).is_null()) && (field!(event, sigev_notify).read() == 2)) {
        let mut copy: Ptr<__cpp2rust_timer_event> =
            libcc2rs::c_malloc((16usize)).reinterpret_cast::<__cpp2rust_timer_event>();
        field!(copy, function)
            .write(field!(field!(field!(event, _sigev_un), _sigev_thread), _function).cloned());
        field!(copy, value).write(field!(event, sigev_value).cloned());
        id = libcc2rs::c_timer_create_thread(
            (clock),
            (FnPtr::<fn(AnyPtr)>::new(__cpp2rust_run_timer_2)),
            ((copy).to_any()),
        );
    } else if !(event).is_null() {
        let mut thread: i32 = 0;
        if (field!(event, sigev_notify).read() == 4) {
            thread = field!(field!(event, _sigev_un), _tid).read();
        }
        id = {
            let mut __tmp_0 = { field!(event, sigev_notify).read() };
            let mut __tmp_1 = { field!(event, sigev_signo).read() };
            let mut __tmp_2 =
                { ((sigval::sival_ptr(field_ptr!(event, sigev_value)).read()).to_int() as u64) };
            libcc2rs::with_foreign_errno(|| {
                libcc2rs::new_timer((clock), (__tmp_0), (__tmp_1), (__tmp_2), (thread))
            })
        };
    } else {
        id = libcc2rs::with_foreign_errno(|| {
            libcc2rs::new_timer((clock), (-1_i32), (0), (0_u64), (0))
        });
    }
    if (id < 0_i64) {
        return -1_i32;
    }
    timer.write(<AnyPtr>::from_int((id) as usize));
    return 0;
}
pub fn timer_delete_4(mut timer: AnyPtr) -> i32 {
    return {
        let mut __tmp_3 = { (timer.to_int() as i64) };
        libcc2rs::with_foreign_errno(|| libcc2rs::delete_timer((__tmp_3)))
    };
}
pub fn timer_settime_5(
    mut timer: AnyPtr,
    mut flags: i32,
    mut value: Ptr<itimerspec>,
    mut old: Ptr<itimerspec>,
) -> i32 {
    let time: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (field!(field!(value, it_interval), tv_sec).read() as i64),
        field!(field!(value, it_interval), tv_nsec).read(),
        (field!(field!(value, it_value), tv_sec).read() as i64),
        field!(field!(value, it_value), tv_nsec).read(),
    ])));
    let old_time: Value<Box<[i64]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i64).collect::<Box<[i64]>>()));
    let mut result: i32 = libcc2rs::c_timer_settime(
        (timer.to_int() as i64),
        (flags),
        (time.decay()),
        (old_time.decay()),
    );
    if ((result == 0) && (!(old).is_null())) {
        field!(field!(old, it_interval), tv_sec)
            .write({ ((*old_time.borrow())[(0) as usize] as ::libc::time_t) });
        field!(field!(old, it_interval), tv_nsec).write({ (*old_time.borrow())[(1) as usize] });
        field!(field!(old, it_value), tv_sec)
            .write({ ((*old_time.borrow())[(2) as usize] as ::libc::time_t) });
        field!(field!(old, it_value), tv_nsec).write({ (*old_time.borrow())[(3) as usize] });
    }
    return result;
}
pub fn timer_gettime_6(mut timer: AnyPtr, mut value: Ptr<itimerspec>) -> i32 {
    let time: Value<Box<[i64]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i64).collect::<Box<[i64]>>()));
    let mut result: i32 = libcc2rs::c_timer_gettime((timer.to_int() as i64), (time.decay()));
    if (result == 0) {
        field!(field!(value, it_interval), tv_sec)
            .write({ ((*time.borrow())[(0) as usize] as ::libc::time_t) });
        field!(field!(value, it_interval), tv_nsec).write({ (*time.borrow())[(1) as usize] });
        field!(field!(value, it_value), tv_sec)
            .write({ ((*time.borrow())[(2) as usize] as ::libc::time_t) });
        field!(field!(value, it_value), tv_nsec).write({ (*time.borrow())[(3) as usize] });
    }
    return result;
}
pub fn timer_getoverrun_7(mut timer: AnyPtr) -> i32 {
    return {
        let mut __tmp_4 = { (timer.to_int() as i64) };
        libcc2rs::with_foreign_errno(|| libcc2rs::overrun_of_timer((__tmp_4)))
    };
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_8 {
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
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_8> {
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
pub struct __sigset_t_struct {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __val: Box<[u64]>,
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
pub struct anon_9 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_9 {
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
    pub __sigaction_handler: anon_9,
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
    pub static __cpp2rust_actions_10: Value<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>> =
        Rc::new(RefCell::new(
            (0..65)
                .map(|_| FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::null())
                .collect::<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>>(),
        ));
);
pub fn __cpp2rust_set_info_11(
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
pub fn __cpp2rust_handle_info_12(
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
        __cpp2rust_set_info_11(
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
            __cpp2rust_actions_10.with(|rc| rc.borrow()[__idx0].clone())
        })
        .call(sig, (info.as_pointer()), AnyPtr::default())
    });
}
pub fn sigemptyset_13(mut set: Ptr<__sigset_t_struct>) -> i32 {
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
pub fn sigaction_14(mut sig: i32, mut act: Ptr<sigaction>, mut old: Ptr<sigaction>) -> i32 {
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
    if ((sig > 0) && (sig < 65)) {
        previous = ({
            let __idx0 = (sig) as usize;
            __cpp2rust_actions_10.with(|rc| rc.borrow()[__idx0].clone())
        });
    }
    if ((!(act).is_null()) && ((field!(act, sa_flags).read() & 4) != 0)) {
        if ((sig > 0) && (sig < 65)) {
            (*__cpp2rust_actions_10.with(Value::clone).borrow_mut())[(sig) as usize] =
                (anon_9::sa_sigaction(field_ptr!(act, __sigaction_handler)).read());
        }
        libcc2rs::set_siginfo_handler(
            (FnPtr::<fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>::new(
                __cpp2rust_handle_info_12,
            )),
        );
    } else if !(act).is_null() {
        handler = (anon_9::sa_handler(field_ptr!(act, __sigaction_handler)).read());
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
        ({ sigemptyset_13((field_ptr!(old, sa_mask))) });
        array_elem!(field_ptr!(old, sa_mask), __val, 0).write({ (*mask.borrow()) });
        if (((*flags.borrow()) & 4) != 0) {
            anon_9::sa_sigaction(field_ptr!(old, __sigaction_handler)).write((previous).clone());
            return 0;
        }
        anon_9::sa_handler(field_ptr!(old, __sigaction_handler)).write((handler).clone());
    }
    return 0;
}
libcc2rs::shared_static!(
    pub static count_15: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static value_16: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn h_17(mut s: i32, mut i: Ptr<siginfo_t_struct>, mut c: AnyPtr) {
    ::libcc2rs::VolatileAccess::new().get({
        (*count_15.with(Value::clone).borrow_mut()).prefix_inc();
    });
    {
        let __rhs = ::std::hint::black_box((sigval::sival_int(field_ptr!(i, si_value)).read()));
        let __access = ::libcc2rs::VolatileAccess::new();
        value_16.with(|rc| *rc.borrow_mut() = __rhs)
    };
}
libcc2rs::shared_static!(
    pub static runs_18: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static m_19: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static cv_20: Value<PthreadCond> = Rc::new(RefCell::new(Default::default()));
);
pub fn run_21(v: sigval) {
    let v: Value<sigval> = Rc::new(RefCell::new(v));
    libcc2rs::c_pthread_mutex_lock((m_19.with(|v| v.as_pointer())));
    runs_18.with(|rc| {
        *rc.borrow_mut() += ((sigval::sival_ptr(v.as_pointer()).read())
            .reinterpret_cast::<i32>()
            .read())
    });
    libcc2rs::c_pthread_cond_signal((cv_20.with(|v| v.as_pointer())));
    libcc2rs::c_pthread_mutex_unlock((m_19.with(|v| v.as_pointer())));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<sigaction> = Rc::new(RefCell::new(sigaction {
        __sigaction_handler: {
            let __u: Value<anon_9> =
                Rc::new(RefCell::new(<anon_9 as ZeroInitialization>::zero_init()));
            anon_9::sa_handler(__u.as_pointer()).write(FnPtr::<fn(i32)>::null());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: FnPtr::<fn()>::null(),
    }));
    anon_9::sa_sigaction(field_ptr!(a.as_pointer(), __sigaction_handler))
        .write(FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::new(h_17));
    (*a.borrow_mut()).sa_flags = 4;
    ({
        sigaction_14(
            (({ __libc_current_sigrtmin_foreign() }) + 1),
            (a.as_pointer()),
            Ptr::<sigaction>::null(),
        )
    });
    let t: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    let u: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    let w: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    let e: Value<sigevent> = <Value<sigevent>>::default();
    {
        let mut __tmp_5 = { (e.as_pointer()).to_any() };
        (__tmp_5).memset((0) as u8, (64usize));
        ((__tmp_5).clone())
    };
    printf!(b"%zu\n", 64usize);
    (*e.borrow_mut()).sigev_notify = (0_i32);
    (*e.borrow_mut()).sigev_signo = (({ __libc_current_sigrtmin_foreign() }) + 1);
    sigval::sival_int(field_ptr!(e.as_pointer(), sigev_value)).write(5);
    printf!(
        b"%d\n",
        ({ timer_create_3(libc::CLOCK_MONOTONIC, (e.as_pointer()), (t.as_pointer()),) })
    );
    let i: Value<itimerspec> = Rc::new(RefCell::new(itimerspec {
        it_interval: ({
            let mut __record: libcc2rs::Timespec = Default::default();
            __record.tv_nsec = 5000000_i64;
            __record
        }),
        it_value: ({
            let mut __record: libcc2rs::Timespec = Default::default();
            __record.tv_nsec = 10000000_i64;
            __record
        }),
    }));
    let o: Value<itimerspec> = <Value<itimerspec>>::default();
    printf!(
        b"%d\n",
        ({
            timer_settime_5(
                { (*t.borrow()).clone() },
                0,
                (i.as_pointer()),
                Ptr::<itimerspec>::null(),
            )
        })
    );
    'loop_: while (::libcc2rs::VolatileAccess::new().get({ count_15.with(|rc| *rc.borrow()) }) < 3)
    {
        libcc2rs::wait_until_signal(None);
    }
    printf!(
        b"%d\n",
        ::libcc2rs::VolatileAccess::new().get({ value_16.with(|rc| *rc.borrow()) })
    );
    ({ timer_gettime_6({ (*t.borrow()).clone() }, (o.as_pointer())) });
    printf!(
        b"%d %d\n",
        (({ (*o.borrow()).it_interval.tv_nsec } == 5000000_i64) as i32),
        (({ (*o.borrow()).it_value.tv_nsec } <= 5000000_i64) as i32)
    );
    printf!(
        b"%d\n",
        ((({ timer_getoverrun_7({ (*t.borrow()).clone() },) }) >= 0) as i32)
    );
    printf!(b"%d\n", ({ timer_delete_4({ (*t.borrow()).clone() },) }));
    let step: Value<i32> = Rc::new(RefCell::new(2));
    (*e.borrow_mut()).sigev_notify = (2_i32);
    sigval::sival_ptr(field_ptr!(e.as_pointer(), sigev_value)).write((step.as_pointer()).to_any());
    (*e.borrow_mut())._sigev_un._sigev_thread._function = FnPtr::<fn(sigval)>::new(run_21);
    (*e.borrow_mut())._sigev_un._sigev_thread._attribute = Ptr::<PthreadAttr>::null();
    printf!(
        b"%d\n",
        ({ timer_create_3(libc::CLOCK_REALTIME, (e.as_pointer()), (u.as_pointer()),) })
    );
    ({
        timer_settime_5(
            { (*u.borrow()).clone() },
            0,
            (i.as_pointer()),
            (o.as_pointer()),
        )
    });
    printf!(b"%ld %ld\n", ({ (*o.borrow()).it_value.tv_sec } as i64), {
        (*o.borrow()).it_value.tv_nsec
    });
    libcc2rs::c_pthread_mutex_lock((m_19.with(|v| v.as_pointer())));
    'loop_: while (runs_18.with(|rc| *rc.borrow()) < 6) {
        libcc2rs::c_pthread_cond_wait(
            (cv_20.with(|v| v.as_pointer())),
            (m_19.with(|v| v.as_pointer())),
        );
    }
    libcc2rs::c_pthread_mutex_unlock((m_19.with(|v| v.as_pointer())));
    printf!(b"%d\n", ({ timer_delete_4({ (*u.borrow()).clone() },) }));
    (*e.borrow_mut()).sigev_notify = (1_i32);
    ({ timer_create_3(libc::CLOCK_MONOTONIC, (e.as_pointer()), (w.as_pointer())) });
    (*i.borrow_mut()).it_value.tv_sec = (100 as ::libc::time_t);
    ({
        timer_settime_5(
            { (*w.borrow()).clone() },
            0,
            (i.as_pointer()),
            Ptr::<itimerspec>::null(),
        )
    });
    ({ timer_gettime_6({ (*w.borrow()).clone() }, (o.as_pointer())) });
    printf!(
        b"%ld\n",
        (({ (*o.borrow()).it_value.tv_sec } as i64) + 1_i64)
    );
    ({ timer_delete_4({ (*w.borrow()).clone() }) });
    let mut r: i32 = ({ timer_create_3(12345, (e.as_pointer()), (w.as_pointer())) });
    printf!(
        b"%d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EINVAL) as i32)
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_8);
::libcc2rs::foreign_function!(__libc_current_sigrtmin_foreign = __libc_current_sigrtmin() -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_actions_10.with(|_| ());
    let _ = count_15.with(|_| ());
    let _ = value_16.with(|_| ());
    let _ = runs_18.with(|_| ());
    let _ = m_19.with(|_| ());
    let _ = cv_20.with(|_| ());
}
