extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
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
pub fn sigqueue_7(mut pid: i32, mut sig: i32, value: sigval) -> i32 {
    let value: Value<sigval> = Rc::new(RefCell::new(value));
    return {
        let mut __tmp_0 = { ((sigval::sival_ptr(value.as_pointer()).read()).to_int() as u64) };
        libcc2rs::without_foreign_turn(|| libcc2rs::queue_signal((pid), (sig), (__tmp_0)))
    };
}
pub fn sigaction_8(mut sig: i32, mut act: Ptr<sigaction>, mut old: Ptr<sigaction>) -> i32 {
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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __cpp2rust_notification {
    #[offset(0)]
    #[byte_size(8)]
    pub __function: FnPtr<fn(sigval)>,
    #[offset(8)]
    #[byte_size(8)]
    pub __value: sigval,
}
pub fn __cpp2rust_run_notification_9(mut arg: AnyPtr) -> AnyPtr {
    let mut notification: __cpp2rust_notification = (*arg
        .reinterpret_cast::<__cpp2rust_notification>()
        .upgrade()
        .deref())
    .clone();
    libcc2rs::c_free(((arg).clone()));
    ({ notification.__function.call(notification.__value.clone()) });
    return AnyPtr::default();
}
pub fn __cpp2rust_notify_10(mut event: Ptr<sigevent>) {
    if (event.with(|__s| __s.sigev_notify) == (0_i32)) {
        ({
            sigqueue_7(
                ::std::process::id() as i32,
                event.with(|__s| __s.sigev_signo),
                event.with(|__s| __s.sigev_value.clone()),
            )
        });
    } else if (event.with(|__s| __s.sigev_notify) == (2_i32)) {
        let mut notification: Ptr<__cpp2rust_notification> =
            libcc2rs::c_malloc((16usize)).reinterpret_cast::<__cpp2rust_notification>();
        field!(notification, __function)
            .write(event.with(|__s| __s._sigev_un._sigev_thread._function.clone()));
        field!(notification, __value).write(event.with(|__s| __s.sigev_value.clone()));
        let thread: Value<u64> = Rc::new(RefCell::new(0_u64));
        libcc2rs::c_pthread_create(
            (thread.as_pointer()),
            (Ptr::<PthreadAttr>::null()),
            (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(__cpp2rust_run_notification_9)),
            ((notification).to_any()),
        );
        libcc2rs::c_pthread_detach(({ (*thread.borrow()) }));
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(120)]
pub struct aiocb {
    #[offset(0)]
    pub aio_fildes: i32,
    #[offset(4)]
    pub aio_lio_opcode: i32,
    #[offset(8)]
    pub aio_reqprio: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub aio_buf: AnyPtr,
    #[offset(24)]
    pub aio_nbytes: usize,
    #[offset(32)]
    #[byte_size(64)]
    pub aio_sigevent: sigevent,
    #[offset(96)]
    pub __error_code: i32,
    #[offset(104)]
    pub __return_value: isize,
    #[offset(112)]
    pub aio_offset: i64,
}
pub type anon_11 = u32;
pub const anon_11_LIO_READ: anon_11 = 0;
pub const anon_11_LIO_WRITE: anon_11 = 1;
pub const anon_11_LIO_NOP: anon_11 = 2;
pub type anon_12 = u32;
pub const anon_12_LIO_WAIT: anon_12 = 0;
pub const anon_12_LIO_NOWAIT: anon_12 = 1;
pub fn __cpp2rust_aio_end_13(mut cb: Ptr<aiocb>, mut result: isize) -> i32 {
    field!(cb, __return_value).write(result);
    let __rhs = if (result < 0_isize) {
        (libcc2rs::cpp2rust_errno().read())
    } else {
        0
    };
    field!(cb, __error_code).write(__rhs);
    ({ __cpp2rust_notify_10((field_ptr!(cb, aio_sigevent))) });
    return 0;
}
pub fn aio_read_14(mut cb: Ptr<aiocb>) -> i32 {
    let mut n: isize = libcc2rs::c_pread(
        (cb.with(|__s| __s.aio_fildes)),
        (cb.with(|__s| __s.aio_buf.clone())),
        (cb.with(|__s| __s.aio_nbytes)),
        (cb.with(|__s| __s.aio_offset) as ::libc::off_t),
    );
    if ((n < 0_isize) && ((libcc2rs::cpp2rust_errno().read()) == libc::ESPIPE)) {
        n = libcc2rs::c_read(
            (cb.with(|__s| __s.aio_fildes)),
            (cb.with(|__s| __s.aio_buf.clone())),
            (cb.with(|__s| __s.aio_nbytes)),
        );
    }
    return ({ __cpp2rust_aio_end_13(cb, n) });
}
pub fn aio_write_15(mut cb: Ptr<aiocb>) -> i32 {
    let mut n: isize = libcc2rs::c_pwrite(
        (cb.with(|__s| __s.aio_fildes)),
        (cb.with(|__s| __s.aio_buf.clone())),
        (cb.with(|__s| __s.aio_nbytes)),
        (cb.with(|__s| __s.aio_offset) as ::libc::off_t),
    );
    if ((n < 0_isize) && ((libcc2rs::cpp2rust_errno().read()) == libc::ESPIPE)) {
        n = libcc2rs::c_write(
            (cb.with(|__s| __s.aio_fildes)),
            (cb.with(|__s| __s.aio_buf.clone())),
            (cb.with(|__s| __s.aio_nbytes)),
        );
    }
    return ({ __cpp2rust_aio_end_13(cb, n) });
}
pub fn aio_error_16(mut cb: Ptr<aiocb>) -> i32 {
    return cb.with(|__s| __s.__error_code);
}
pub fn aio_return_17(mut cb: Ptr<aiocb>) -> isize {
    return cb.with(|__s| __s.__return_value);
}
pub fn aio_suspend_18(
    mut list: Ptr<Ptr<aiocb>>,
    mut count: i32,
    mut time: Ptr<libcc2rs::Timespec>,
) -> i32 {
    return 0;
}
pub fn lio_listio_19(
    mut mode: i32,
    mut list: Ptr<Ptr<aiocb>>,
    mut count: i32,
    mut event: Ptr<sigevent>,
) -> i32 {
    if ((mode != (anon_12_LIO_WAIT as i32)) && (mode != (anon_12_LIO_NOWAIT as i32))) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    let mut failed: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < count) {
            'for_body: {
                let mut cb: Ptr<aiocb> = (elem!(list, i).read());
                if ((!(!(cb).is_null()))
                    || (cb.with(|__s| __s.aio_lio_opcode) == (anon_11_LIO_NOP as i32)))
                {
                    break 'for_body;
                }
                if (cb.with(|__s| __s.aio_lio_opcode) == (anon_11_LIO_READ as i32)) {
                    ({ aio_read_14((cb).clone()) });
                } else {
                    ({ aio_write_15((cb).clone()) });
                }
                failed |= cb.with(|__s| __s.__error_code);
            }
            i.prefix_inc();
        }
    }
    if (mode == (anon_12_LIO_NOWAIT as i32)) {
        if !(event).is_null() {
            ({ __cpp2rust_notify_10((event).clone()) });
        }
    } else if (failed != 0) {
        libcc2rs::cpp2rust_errno().write(libc::EIO);
        return -1_i32;
    }
    return 0;
}
libcc2rs::shared_static!(
    pub static got_20: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn h_21(mut s: i32, mut i: Ptr<siginfo_t_struct>, mut c: AnyPtr) {
    {
        let __rhs = ::std::hint::black_box((sigval::sival_int(field_ptr!(i, si_value)).read()));
        let __access = ::libcc2rs::VolatileAccess::new();
        got_20.with(|rc| *rc.borrow_mut() = __rhs)
    };
}
libcc2rs::shared_static!(
    pub static done_22: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn f_23(v: sigval) {
    let v: Value<sigval> = Rc::new(RefCell::new(v));
    {
        let __rhs = ::std::hint::black_box((sigval::sival_int(v.as_pointer()).read()));
        let __access = ::libcc2rs::VolatileAccess::new();
        done_22.with(|rc| *rc.borrow_mut() = __rhs)
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let name: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"/tmp/cpp2rust-aio-XXXXXX\0",
    )));
    let mut fd: i32 = libcc2rs::c_mkstemp((name.decay()));
    match (name.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    let a: Value<aiocb> = <Value<aiocb>>::default();
    {
        let mut __tmp_1 = { (a.as_pointer()).to_any() };
        (__tmp_1).memset((0) as u8, (120usize));
        ((__tmp_1).clone())
    };
    let text: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"0123456789\0")));
    (*a.borrow_mut()).aio_fildes = fd;
    (*a.borrow_mut()).aio_buf = (text.decay()).to_any();
    (*a.borrow_mut()).aio_nbytes = 10_usize;
    (*a.borrow_mut()).aio_offset = 3_i64;
    (*a.borrow_mut()).aio_sigevent.sigev_notify = (1_i32);
    printf!(b"%d\n", ({ aio_write_15((a.as_pointer()),) }));
    let list: Value<Box<[Ptr<aiocb>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([(a.as_pointer())])));
    'loop_: while (({ aio_error_16((a.as_pointer())) }) == libc::EINPROGRESS) {
        ({ aio_suspend_18(list.decay(), 1, Ptr::<libcc2rs::Timespec>::null()) });
    }
    printf!(
        b"%d %zd\n",
        ({ aio_error_16((a.as_pointer()),) }),
        ({ aio_return_17((a.as_pointer()),) })
    );
    let s: Value<sigaction> = Rc::new(RefCell::new(sigaction {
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
    anon_2::sa_sigaction(field_ptr!(s.as_pointer(), __sigaction_handler))
        .write(FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::new(h_21));
    (*s.borrow_mut()).sa_flags = 4;
    ({ sigaction_8(10, (s.as_pointer()), Ptr::<sigaction>::null()) });
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 5])));
    (*a.borrow_mut()).aio_buf = (b.decay()).to_any();
    (*a.borrow_mut()).aio_nbytes = 4_usize;
    (*a.borrow_mut()).aio_offset = 5_i64;
    (*a.borrow_mut()).aio_sigevent.sigev_notify = (0_i32);
    (*a.borrow_mut()).aio_sigevent.sigev_signo = 10;
    sigval::sival_int(field_ptr!(
        field_ptr!(a.as_pointer(), aio_sigevent),
        sigev_value
    ))
    .write(77);
    printf!(b"%d\n", ({ aio_read_14((a.as_pointer()),) }));
    'loop_: while !(::libcc2rs::VolatileAccess::new().get({ got_20.with(|rc| *rc.borrow()) }) != 0)
    {
        libcc2rs::c_usleep((1000_u32));
    }
    printf!(
        b"%d %zd %s\n",
        ::libcc2rs::VolatileAccess::new().get({ got_20.with(|rc| *rc.borrow()) }),
        ({ aio_return_17((a.as_pointer()),) }),
        b.decay()
    );
    (*a.borrow_mut()).aio_sigevent.sigev_notify = (2_i32);
    (*a.borrow_mut())
        .aio_sigevent
        ._sigev_un
        ._sigev_thread
        ._function = FnPtr::<fn(sigval)>::new(f_23);
    (*a.borrow_mut())
        .aio_sigevent
        ._sigev_un
        ._sigev_thread
        ._attribute = Ptr::<PthreadAttr>::null();
    sigval::sival_int(field_ptr!(
        field_ptr!(a.as_pointer(), aio_sigevent),
        sigev_value
    ))
    .write(78);
    ({ aio_read_14((a.as_pointer())) });
    'loop_: while !(::libcc2rs::VolatileAccess::new().get({ done_22.with(|rc| *rc.borrow()) }) != 0)
    {
        libcc2rs::c_usleep((1000_u32));
    }
    printf!(
        b"%d\n",
        ::libcc2rs::VolatileAccess::new().get({ done_22.with(|rc| *rc.borrow()) })
    );
    let c: Value<Box<[Box<[i8]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([0_i8; 3]),
        Box::<[_]>::from([0; 3]),
    ])));
    let x: Value<Box<[aiocb]>> = Rc::new(RefCell::new(
        (0..2).map(|_| <aiocb>::default()).collect::<Box<[aiocb]>>(),
    ));
    {
        let mut __tmp_2 = { (x.decay()).to_any() };
        (__tmp_2).memset((0) as u8, (240usize));
        ((__tmp_2).clone())
    };
    let l: Value<Box<[Ptr<aiocb>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (x.decay().offset(0)),
        Ptr::<aiocb>::null(),
        (x.decay().offset(1)),
    ])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*x.borrow_mut())[(i) as usize].aio_fildes = fd;
                (*x.borrow_mut())[(i) as usize].aio_buf = (c.decay().offset(i).decay()).to_any();
                (*x.borrow_mut())[(i) as usize].aio_nbytes = 2_usize;
                (*x.borrow_mut())[(i) as usize].aio_offset = ((3 + (4 * i)) as i64);
                (*x.borrow_mut())[(i) as usize].aio_lio_opcode = (anon_11_LIO_READ as i32);
                (*x.borrow_mut())[(i) as usize].aio_sigevent.sigev_notify = (1_i32);
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%d\n",
        ({
            lio_listio_19(
                (anon_12_LIO_WAIT as i32),
                l.decay(),
                3,
                Ptr::<sigevent>::null(),
            )
        })
    );
    printf!(
        b"%s %s\n",
        c.decay().offset(0).decay(),
        c.decay().offset(1).decay()
    );
    (*x.borrow_mut())[(0) as usize].aio_fildes = 900;
    printf!(
        b"%d\n",
        ({
            lio_listio_19(
                (anon_12_LIO_WAIT as i32),
                l.decay(),
                3,
                Ptr::<sigevent>::null(),
            )
        })
    );
    printf!(
        b"%d\n",
        ((({ aio_error_16((x.decay().offset(0)),) }) == libc::EBADF) as i32)
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_actions_3.with(|_| ());
    let _ = got_20.with(|_| ());
    let _ = done_22.with(|_| ());
}
