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
pub fn sigaction_5(mut sig: i32, mut act: Ptr<sigaction>, mut old: Ptr<sigaction>) -> i32 {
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
thread_local!(
    pub static n_6: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static total_7: Value<i64> = Rc::new(RefCell::new(0_i64));
);
pub fn h_8(mut s: i32) {
    ::libcc2rs::VolatileAccess::new().get({
        (*n_6.with(Value::clone).borrow_mut()).postfix_inc();
    });
    {
        let __rhs = ::std::hint::black_box(
            (::libcc2rs::VolatileAccess::new().get({ total_7.with(|rc| *rc.borrow()) }) + 1_i64),
        );
        let __access = ::libcc2rs::VolatileAccess::new();
        total_7.with(|rc| *rc.borrow_mut() = __rhs)
    };
}
pub fn info_9(mut s: i32, mut i: Ptr<siginfo_t_struct>, mut c: AnyPtr) {
    {
        let __rhs = ::std::hint::black_box((({ i.with(|__s| __s.si_signo) } == { s }) as i32));
        let __access = ::libcc2rs::VolatileAccess::new();
        n_6.with(|rc| *rc.borrow_mut() += __rhs)
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let sa: Value<sigaction> = Rc::new(RefCell::new(sigaction {
        __sigaction_handler: {
            let __u: Value<anon_0> =
                Rc::new(RefCell::new(<anon_0 as ZeroInitialization>::zero_init()));
            anon_0::sa_handler(__u.as_pointer()).write(FnPtr::<fn(i32)>::null());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: FnPtr::<fn()>::null(),
    }));
    anon_0::sa_handler(field_ptr!(sa.as_pointer(), __sigaction_handler))
        .write(FnPtr::<fn(i32)>::new(h_8));
    (*sa.borrow_mut()).sa_flags = 268435456;
    ({ sigemptyset_4((field_ptr!(sa.as_pointer(), sa_mask))) });
    ({ sigaction_5(14, (sa.as_pointer()), Ptr::<sigaction>::null()) });
    let sb: Value<sigaction> = Rc::new(RefCell::new(sigaction {
        __sigaction_handler: {
            let __u: Value<anon_0> =
                Rc::new(RefCell::new(<anon_0 as ZeroInitialization>::zero_init()));
            anon_0::sa_handler(__u.as_pointer()).write(FnPtr::<fn(i32)>::null());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: FnPtr::<fn()>::null(),
    }));
    anon_0::sa_sigaction(field_ptr!(sb.as_pointer(), __sigaction_handler))
        .write(FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::new(info_9));
    (*sb.borrow_mut()).sa_flags = 4;
    ({ sigemptyset_4((field_ptr!(sb.as_pointer(), sa_mask))) });
    ({ sigaction_5(10, (sb.as_pointer()), Ptr::<sigaction>::null()) });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                ({ ualarm_foreign(200_u32, 200_u32) });
                'loop_: while (::libcc2rs::VolatileAccess::new()
                    .get({ n_6.with(|rc| *rc.borrow()) })
                    < (300 * (i + 1)))
                {}
                ({ ualarm_foreign(0_u32, 0_u32) });
            }
            i.postfix_inc();
        }
    }
    let mut before: i64 =
        ::libcc2rs::VolatileAccess::new().get({ total_7.with(|rc| *rc.borrow()) });
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        total_7.with(|rc| *rc.borrow_mut() = 0_i64)
    };
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        total_7.with(|rc| *rc.borrow_mut() += 5_i64)
    };
    ::libcc2rs::VolatileAccess::new().get({
        (*total_7.with(Value::clone).borrow_mut()).prefix_inc();
    });
    printf!(
        b"%d %ld\n",
        ((before >= 900_i64) as i32),
        ::libcc2rs::VolatileAccess::new().get({ total_7.with(|rc| *rc.borrow()) })
    );
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        n_6.with(|rc| *rc.borrow_mut() = 0)
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 1000) {
            'for_body: {
                libcc2rs::send_signal((::std::process::id() as i32), (10));
            }
            i.postfix_inc();
        }
    }
    printf!(
        b"%d\n",
        ::libcc2rs::VolatileAccess::new().get({ n_6.with(|rc| *rc.borrow()) })
    );
    0
}
::libcc2rs::foreign_function!(ualarm_foreign = ualarm(a0: u32 , a1: u32 , ) -> u32 );
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_actions_1.with(|_| ());
    let _ = n_6.with(|_| ());
    let _ = total_7.with(|_| ());
}
