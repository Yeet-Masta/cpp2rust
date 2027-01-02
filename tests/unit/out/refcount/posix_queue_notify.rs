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
#[byte_size(64)]
pub struct mq_attr {
    #[offset(0)]
    pub mq_flags: i64,
    #[offset(8)]
    pub mq_maxmsg: i64,
    #[offset(16)]
    pub mq_msgsize: i64,
    #[offset(24)]
    pub mq_curmsgs: i64,
    #[offset(32)]
    #[byte_size(32)]
    #[array_len(4)]
    pub __pad: Box<[i64]>,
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
pub fn sigemptyset_3(mut set: Ptr<__sigset_t_struct>) -> i32 {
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
pub fn sigaddset_4(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if (sig < 1) || (sig > 64) || (sig == 32) || (sig == 33) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    {
        array_elem!(set, __val, 0).with_mut(|__v| *__v = *__v | (1_u64 << (sig - 1)))
    };
    return 0;
}
pub fn pthread_sigmask_5(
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
            sigemptyset_3((old).clone())
        };
        array_elem!(old, __val, 0).write(mask);
    }
    return *error.borrow();
}
pub fn sigprocmask_6(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let mut error: i32 = { pthread_sigmask_5(how, (set).clone(), (old).clone()) };
    if error != 0 {
        let __rhs = error;
        libcc2rs::cpp2rust_errno().write(__rhs);
        return -1_i32;
    }
    return 0;
}
pub fn sigtimedwait_7(
    mut set: Ptr<__sigset_t_struct>,
    mut info: Ptr<siginfo_t_struct>,
    mut time: Ptr<libcc2rs::Timespec>,
) -> i32 {
    if (!(time).is_null())
        && ((field!(time, tv_sec).read() < (0 as ::libc::time_t))
            || (field!(time, tv_nsec).read() < 0_i64)
            || (field!(time, tv_nsec).read() >= 1000000000_i64))
    {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    let f: Value<Box<[i64]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i64).collect::<Box<[i64]>>()));
    let mut sig: i32 = {
        let mut __tmp_0 = { array_elem!(set, __val, 0).read() };
        let mut __tmp_1 = {
            (if !(time).is_null() {
                field!(time, tv_sec).read()
            } else {
                -1_i32 as ::libc::time_t
            } as i64)
        };
        let mut __tmp_2 = {
            if !(time).is_null() {
                field!(time, tv_nsec).read()
            } else {
                0_i64
            }
        };
        let mut __tmp_3 = { f.decay() };
        let (__fields, __signal) = libcc2rs::without_foreign_turn(|| {
            libcc2rs::wait_for_signal_info(__tmp_0, __tmp_1, __tmp_2)
        });
        for (__i, __field) in __fields.into_iter().enumerate() {
            (__tmp_3).offset(__i).write(__field);
        }
        __signal
    };
    if (sig > 0) && (!(info).is_null()) {
        {
            __cpp2rust_set_info_2(
                (info).clone(),
                sig,
                { (*f.borrow())[(0) as usize] as i32 },
                { (*f.borrow())[(1) as usize] as i32 },
                { (*f.borrow())[(2) as usize] as i32 },
                { (*f.borrow())[(3) as usize] as u32 },
                { (*f.borrow())[(4) as usize] as i32 },
                { (*f.borrow())[(5) as usize] },
                { (*f.borrow())[(6) as usize] as i32 },
                { (*f.borrow())[(7) as usize] as u64 },
            )
        };
    }
    return sig;
}
pub fn sigwaitinfo_8(mut set: Ptr<__sigset_t_struct>, mut info: Ptr<siginfo_t_struct>) -> i32 {
    return { sigtimedwait_7(set, info, Ptr::<libcc2rs::Timespec>::null()) };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(72)]
pub struct __cpp2rust_queue_event {
    #[offset(0)]
    #[byte_size(64)]
    pub __event: sigevent,
    #[offset(64)]
    pub __queue: i32,
    #[offset(68)]
    pub __is_cancelled: i32,
}
libcc2rs::shared_static!(
    pub static __cpp2rust_queue_event_9: Value<Ptr<__cpp2rust_queue_event>> =
        Rc::new(RefCell::new(Ptr::<__cpp2rust_queue_event>::null()));
);
pub fn __cpp2rust_wait_for_message_10(mut arg: AnyPtr) -> AnyPtr {
    let mut event: Ptr<__cpp2rust_queue_event> = arg.reinterpret_cast::<__cpp2rust_queue_event>();
    let queue: Value<libcc2rs::Pollfd> = Rc::new(RefCell::new({
        let mut __record: libcc2rs::Pollfd = Default::default();
        __record.fd = field!(event, __queue).read();
        __record.events = 1_i16;
        __record
    }));
    'loop_: while (!(field!(event, __is_cancelled).read() != 0))
        && (libcc2rs::c_poll(queue.as_pointer(), 1 as ::libc::nfds_t, 10) == 0)
    {}
    if !(field!(event, __is_cancelled).read() != 0) {
        __cpp2rust_queue_event_9
            .with(|rc| *rc.borrow_mut() = Ptr::<__cpp2rust_queue_event>::null());
        {
            field!(
                field!(field!(field!(event, __event), _sigev_un), _sigev_thread),
                _function
            )
            .cloned()
            .call(field!(field!(event, __event), sigev_value).cloned())
        };
    }
    libcc2rs::c_free((event).to_any());
    return AnyPtr::default();
}
pub fn mq_notify_11(mut queue: i32, mut event: Ptr<sigevent>) -> i32 {
    if (!(*__cpp2rust_queue_event_9.with(Value::clone).borrow()).is_null())
        && (!(!(event).is_null()))
    {
        field!(
            *__cpp2rust_queue_event_9.with(Value::clone).borrow(),
            __is_cancelled
        )
        .write(1);
        __cpp2rust_queue_event_9
            .with(|rc| *rc.borrow_mut() = Ptr::<__cpp2rust_queue_event>::null());
        return 0;
    }
    if !(!(event).is_null()) {
        return libcc2rs::c_mq_notify(queue, -1_i32, 0, 0_u64);
    }
    if field!(event, sigev_notify).read() != (2_i32) {
        return libcc2rs::c_mq_notify(
            queue,
            field!(event, sigev_notify).read(),
            field!(event, sigev_signo).read(),
            (sigval::sival_ptr(field_ptr!(event, sigev_value)).read()).to_int() as u64,
        );
    }
    let mut copy: Ptr<__cpp2rust_queue_event> =
        libcc2rs::c_calloc(1_usize, 72usize).reinterpret_cast::<__cpp2rust_queue_event>();
    field!(copy, __event).write({ (*event.upgrade().deref()).clone() });
    field!(copy, __queue).write(queue);
    __cpp2rust_queue_event_9.with(|rc| *rc.borrow_mut() = (copy).clone());
    let thread: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        thread.as_pointer(),
        Ptr::<PthreadAttr>::null(),
        FnPtr::<fn(AnyPtr) -> AnyPtr>::new(__cpp2rust_wait_for_message_10),
        (copy).to_any(),
    );
    libcc2rs::c_pthread_detach({ *thread.borrow() });
    return 0;
}
libcc2rs::shared_static!(
    pub static queue_12: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static done_13: Value<Semaphore> = Rc::new(RefCell::new(Default::default()));
);
pub fn on_message_14(value: sigval) {
    let value: Value<sigval> = Rc::new(RefCell::new(value));
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    {
        sigemptyset_3(set.as_pointer())
    };
    {
        sigaddset_4(set.as_pointer(), 10)
    };
    {
        pthread_sigmask_5(0, set.as_pointer(), Ptr::<__sigset_t_struct>::null())
    };
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        mq_receive_foreign(
            queue_12.with(|rc| *rc.borrow()),
            text.decay(),
            ::std::mem::size_of::<[i8; 16]>(),
            Ptr::<u32>::null(),
        )
    };
    printf!(
        b"%s %d\n",
        text.decay(),
        sigval::sival_int(value.as_pointer()).read()
    );
    libcc2rs::c_sem_post(done_13.with(|v| v.as_pointer()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    {
        sigemptyset_3(set.as_pointer())
    };
    {
        sigaddset_4(set.as_pointer(), 10)
    };
    {
        sigprocmask_6(0, set.as_pointer(), Ptr::<__sigset_t_struct>::null())
    };
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_4 = { name.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"/cpp2rust-notify-%d")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([((::std::process::id() as i32) as i32).into()]),
            )
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_4).write_c_bytes(&__b[..__n]);
            elem!(__tmp_4, __n).write(0);
        }
        __b.len() as i32
    };
    let attr: Value<mq_attr> = Rc::new(RefCell::new(mq_attr {
        mq_flags: 0_i64,
        mq_maxmsg: 2_i64,
        mq_msgsize: 16_i64,
        mq_curmsgs: 0_i64,
        __pad: Box::<[_]>::from([0; 4]),
    }));
    let __rhs = libcc2rs::c_mq_open(
        name.decay(),
        ::libc::O_CREAT | ::libc::O_RDWR,
        &Box::<[VaArg]>::from([(384).into(), (attr.as_pointer()).into()]),
    );
    queue_12.with(|rc| *rc.borrow_mut() = __rhs);
    libcc2rs::c_sem_init(done_13.with(|v| v.as_pointer()), 0_u32);
    let event: Value<sigevent> = Rc::new(RefCell::new(sigevent {
        sigev_value: <sigval>::default(),
        sigev_signo: 0_i32,
        sigev_notify: (2_i32),
        _sigev_un: anon_0 {
            _tid: 0_i32,
            _sigev_thread: anon_1 {
                _function: FnPtr::<fn(sigval)>::new(on_message_14),
                _attribute: Ptr::<PthreadAttr>::null(),
            },
            _pad: Box::<[_]>::from([0; 6]),
        },
    }));
    sigval::sival_int(field_ptr!(event.as_pointer(), sigev_value)).write(42);
    printf!(b"%d\n", {
        mq_notify_11(queue_12.with(|rc| *rc.borrow()), event.as_pointer())
    });
    {
        mq_send_foreign(
            queue_12.with(|rc| *rc.borrow()),
            Ptr::<i8>::from_string_literal(b"hello"),
            6_usize,
            0_u32,
        )
    };
    libcc2rs::c_sem_wait(done_13.with(|v| v.as_pointer()));
    let by_signal: Value<sigevent> = Rc::new(RefCell::new(sigevent {
        sigev_value: <sigval>::default(),
        sigev_signo: 10,
        sigev_notify: (0_i32),
        _sigev_un: <anon_0>::default(),
    }));
    sigval::sival_int(field_ptr!(by_signal.as_pointer(), sigev_value)).write(7);
    printf!(b"%d\n", {
        mq_notify_11(queue_12.with(|rc| *rc.borrow()), by_signal.as_pointer())
    });
    printf!(b"%d", {
        mq_notify_11(queue_12.with(|rc| *rc.borrow()), by_signal.as_pointer())
    });
    printf!(
        b" %d\n",
        ((libcc2rs::cpp2rust_errno().read()) == libc::EBUSY) as i32
    );
    {
        mq_send_foreign(
            queue_12.with(|rc| *rc.borrow()),
            Ptr::<i8>::from_string_literal(b"again"),
            6_usize,
            0_u32,
        )
    };
    let info: Value<siginfo_t_struct> = <Value<siginfo_t_struct>>::default();
    printf!(
        b"%d %d\n",
        (({ sigwaitinfo_8(set.as_pointer(), info.as_pointer(),) }) == 10) as i32,
        sigval::sival_int(field_ptr!(info.as_pointer(), si_value)).read()
    );
    printf!(b"%d\n", {
        mq_notify_11(queue_12.with(|rc| *rc.borrow()), Ptr::<sigevent>::null())
    });
    {
        mq_close_foreign(queue_12.with(|rc| *rc.borrow()))
    };
    {
        mq_unlink_foreign(name.decay())
    };
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(mq_attr);
::libcc2rs::foreign_function!(mq_receive_foreign = mq_receive(a0: i32 , a1: Ptr< i8 > , a2: usize , a3: Ptr< u32 > , ) -> isize );
::libcc2rs::foreign_function!(mq_send_foreign = mq_send(a0: i32 , a1: Ptr< i8 > , a2: usize , a3: u32 , ) -> i32 );
::libcc2rs::foreign_function!(mq_close_foreign = mq_close(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function!(mq_unlink_foreign = mq_unlink(a0: Ptr< i8 > [libcc2rs::ForeignExtent::String], ) -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_queue_event_9.with(|_| ());
    let _ = queue_12.with(|_| ());
    let _ = done_13.with(|_| ());
}
