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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct stack_t {
    #[offset(0)]
    #[byte_size(8)]
    pub ss_sp: AnyPtr,
    #[offset(8)]
    pub ss_flags: i32,
    #[offset(16)]
    pub ss_size: usize,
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
    {
        __cpp2rust_set_info_2(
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
            __cpp2rust_actions_1.with(|rc| rc.borrow()[__idx0].clone())
        })
        .call(sig, info.as_pointer(), AnyPtr::default())
    };
}
pub fn sigemptyset_4(mut set: Ptr<__sigset_t_struct>) -> i32 {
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
pub fn sigaddset_5(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if (sig < 1) || (sig > 64) || (sig == 32) || (sig == 33) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    {
        array_elem!(set, __val, 0).with_mut(|__v| *__v = *__v | (1_u64 << (sig - 1)))
    };
    return 0;
}
pub fn sigismember_6(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if (sig < 1) || (sig > 64) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    return (({ array_elem!(set, __val, 0).read() } >> { sig - 1 }) & 1_u64) as i32;
}
pub fn sigisemptyset_7(mut set: Ptr<__sigset_t_struct>) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while { i as usize } < {
            (::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize)
        } {
            'for_body: {
                if array_elem!(set, __val, i).read() != 0 {
                    return 0;
                }
            }
            i.prefix_inc();
        }
    }
    return 1;
}
pub fn sigandset_8(
    mut set: Ptr<__sigset_t_struct>,
    mut left: Ptr<__sigset_t_struct>,
    mut right: Ptr<__sigset_t_struct>,
) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while { i as usize } < {
            (::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize)
        } {
            'for_body: {
                array_elem!(set, __val, i).write(
                    { array_elem!(left, __val, i).read() } & {
                        array_elem!(right, __val, i).read()
                    },
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn sigorset_9(
    mut set: Ptr<__sigset_t_struct>,
    mut left: Ptr<__sigset_t_struct>,
    mut right: Ptr<__sigset_t_struct>,
) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while { i as usize } < {
            (::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize)
        } {
            'for_body: {
                array_elem!(set, __val, i).write(
                    { array_elem!(left, __val, i).read() } | {
                        array_elem!(right, __val, i).read()
                    },
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn pthread_sigmask_10(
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
            sigemptyset_4((old).clone())
        };
        array_elem!(old, __val, 0).write(mask);
    }
    return *error.borrow();
}
pub fn sigprocmask_11(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let mut error: i32 = { pthread_sigmask_10(how, (set).clone(), (old).clone()) };
    if error != 0 {
        let __rhs = error;
        libcc2rs::cpp2rust_errno().write(__rhs);
        return -1_i32;
    }
    return 0;
}
pub fn sigaction_12(mut sig: i32, mut act: Ptr<sigaction>, mut old: Ptr<sigaction>) -> i32 {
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
            __cpp2rust_actions_1.with(|rc| rc.borrow()[__idx0].clone())
        };
    }
    if (!(act).is_null()) && ((field!(act, sa_flags).read() & 4) != 0) {
        if (sig > 0) && (sig < 65) {
            (*__cpp2rust_actions_1.with(Value::clone).borrow_mut())[(sig) as usize] =
                anon_0::sa_sigaction(field_ptr!(act, __sigaction_handler)).read();
        }
        libcc2rs::set_siginfo_handler(
            FnPtr::<fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>::new(__cpp2rust_handle_info_3),
        );
    } else if !(act).is_null() {
        handler = anon_0::sa_handler(field_ptr!(act, __sigaction_handler)).read();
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
            sigemptyset_4(field_ptr!(old, sa_mask))
        };
        array_elem!(field_ptr!(old, sa_mask), __val, 0).write({ *mask.borrow() });
        if ((*flags.borrow()) & 4) != 0 {
            anon_0::sa_sigaction(field_ptr!(old, __sigaction_handler)).write((previous).clone());
            return 0;
        }
        anon_0::sa_handler(field_ptr!(old, __sigaction_handler)).write((handler).clone());
    }
    return 0;
}
pub fn sigaltstack_13(mut stack: Ptr<stack_t>, mut old: Ptr<stack_t>) -> i32 {
    let old_stack: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    let old_flags: Value<i32> = Rc::new(RefCell::new(0_i32));
    let old_size: Value<u64> = Rc::new(RefCell::new(0_u64));
    let mut result: i32 = libcc2rs::c_sigaltstack(
        (((!((stack).is_null())) as i32) != 0).then_some((
            if !(stack).is_null() {
                field!(stack, ss_sp).cloned()
            } else {
                AnyPtr::default()
            },
            if !(stack).is_null() {
                field!(stack, ss_flags).read()
            } else {
                0
            },
            if !(stack).is_null() {
                field!(stack, ss_size).read()
            } else {
                0_usize
            } as u64,
        )),
        old_stack.as_pointer(),
        old_flags.as_pointer(),
        old_size.as_pointer(),
    );
    if (result == 0) && (!(old).is_null()) {
        field!(old, ss_sp).write({ (*old_stack.borrow()).clone() });
        field!(old, ss_flags).write({ *old_flags.borrow() });
        field!(old, ss_size).write({ (*old_size.borrow()) as usize });
    }
    return result;
}
pub fn sigset_14(mut sig: i32, mut handler: FnPtr<fn(i32)>) -> FnPtr<fn(i32)> {
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    let old_set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    {
        sigemptyset_4(set.as_pointer())
    };
    if ({ sigaddset_5(set.as_pointer(), sig) }) < 0 {
        return <FnPtr<fn(i32)>>::from_int((-1_i32) as usize);
    }
    let action: Value<sigaction> = <Value<sigaction>>::default();
    if handler == <FnPtr<fn(i32)>>::from_int((2) as usize) {
        if (({ sigprocmask_11(0, set.as_pointer(), old_set.as_pointer()) }) < 0)
            || (({ sigaction_12(sig, Ptr::<sigaction>::null(), action.as_pointer()) }) < 0)
        {
            return <FnPtr<fn(i32)>>::from_int((-1_i32) as usize);
        }
    } else {
        let new_action: Value<sigaction> = <Value<sigaction>>::default();
        anon_0::sa_handler(field_ptr!(new_action.as_pointer(), __sigaction_handler))
            .write((handler).clone());
        (*new_action.borrow_mut()).sa_flags = 0;
        {
            sigemptyset_4(field_ptr!(new_action.as_pointer(), sa_mask))
        };
        if (({ sigaction_12(sig, new_action.as_pointer(), action.as_pointer()) }) < 0)
            || (({ sigprocmask_11(1, set.as_pointer(), old_set.as_pointer()) }) < 0)
        {
            return <FnPtr<fn(i32)>>::from_int((-1_i32) as usize);
        }
    }
    return if ({ sigismember_6(old_set.as_pointer(), sig) }) != 0 {
        <FnPtr<fn(i32)>>::from_int((2) as usize)
    } else {
        anon_0::sa_handler(field_ptr!(action.as_pointer(), __sigaction_handler)).read()
    };
}
pub fn psiginfo_15(mut info: Ptr<siginfo_t_struct>, mut text: Ptr<i8>) {
    let mut sig: i32 = field!(info, si_signo).read();
    let mut value: i64 = field!(info, si_pid).read() as i64;
    if sig == 29 {
        value = field!(info, si_band).read();
    } else if (sig == 4) || (sig == 8) || (sig == 11) || (sig == 7) {
        value = field!(info, si_addr).cloned().to_int() as i64;
    }
    {
        let __text = if (text).is_null() {
            Vec::new()
        } else {
            (text).to_c_u8_bytes()
        };
        libcc2rs::print_signal(
            &__text,
            (sig, field!(info, si_code).read()),
            value,
            field!(info, si_uid).read() as u32,
            if sig == 17 {
                field!(info, si_status).read()
            } else {
                0
            },
        )
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct random_data {
    #[offset(0)]
    #[byte_size(8)]
    pub fptr: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub rptr: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    pub state: Ptr<i32>,
    #[offset(24)]
    pub rand_type: i32,
    #[offset(28)]
    pub rand_deg: i32,
    #[offset(32)]
    pub rand_sep: i32,
    #[offset(40)]
    #[byte_size(8)]
    pub end_ptr: Ptr<i32>,
}
pub fn random_r_16(mut data: Ptr<random_data>, mut result: Ptr<i32>) -> i32 {
    let mut state: Ptr<i32> = field!(data, state).cloned();
    if field!(data, rand_type).read() == 0 {
        elem!(state, 0).write(
            (((((elem!(state, 0).read()) as u32).wrapping_mul(1103515245_u32 as u32))
                .wrapping_add(12345_u32 as u32))
                & 2147483647_u32) as i32,
        );
        result.write(elem!(state, 0).read());
        return 0;
    }
    let mut front: Ptr<i32> = field!(data, fptr).cloned();
    let mut rear: Ptr<i32> = field!(data, rptr).cloned();
    let mut value: u32 = ((front.read()) as u32).wrapping_add((rear.read()) as u32);
    front.write(value as i32);
    result.write((value >> 1) as i32);
    front.prefix_inc();
    rear.prefix_inc();
    field!(data, fptr).write(
        if { (front).clone() } >= { field!(data, end_ptr).cloned() } {
            (state).clone()
        } else {
            (front).clone()
        },
    );
    field!(data, rptr).write(
        if { (rear).clone() } >= { field!(data, end_ptr).cloned() } {
            (state).clone()
        } else {
            (rear).clone()
        },
    );
    return 0;
}
pub fn srandom_r_17(mut seed: u32, mut data: Ptr<random_data>) -> i32 {
    if (field!(data, rand_type).read() < 0) || (field!(data, rand_type).read() > 4) {
        return -1_i32;
    }
    let mut state: Ptr<i32> = field!(data, state).cloned();
    elem!(state, 0).write(if seed == 0_u32 { 1 } else { seed as i32 });
    if field!(data, rand_type).read() == 0 {
        return 0;
    }
    let mut word: i64 = (elem!(state, 0).read()) as i64;
    let mut degree: i32 = field!(data, rand_deg).read();
    {
        let mut i: i32 = 1;
        'loop_: while i < degree {
            'for_body: {
                word = (16807_i64 * (word % 127773_i64)) - (2836_i64 * (word / 127773_i64));
                if word < 0_i64 {
                    word += 2147483647_i64;
                }
                elem!(state, i).write(word as i32);
            }
            i.prefix_inc();
        }
    }
    field!(data, fptr).write(state.offset((field!(data, rand_sep).read()) as isize));
    field!(data, rptr).write(state.offset((0) as isize));
    {
        let mut skipped: i32 = 0;
        'loop_: while skipped < (degree * 10) {
            'for_body: {
                let ignored: Value<i32> = Rc::new(RefCell::new(0_i32));
                {
                    random_r_16((data).clone(), ignored.as_pointer())
                };
            }
            skipped.prefix_inc();
        }
    }
    return 0;
}
pub fn initstate_r_18(
    mut seed: u32,
    mut memory: Ptr<i8>,
    mut size: usize,
    mut data: Ptr<random_data>,
) -> i32 {
    if size < 8_usize {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    let mut old: Ptr<i32> = field!(data, state).cloned();
    if !((old).is_null()) {
        elem!(old, -1_i32).write(if field!(data, rand_type).read() == 0 {
            0
        } else {
            ({ 5_i64 * ((field!(data, rptr).cloned() - (old).clone()) as i64) } + {
                field!(data, rand_type).read() as i64
            }) as i32
        });
    }
    let mut type_: i32 = if size >= 256_usize {
        4
    } else {
        if size >= 128_usize {
            3
        } else {
            if size >= 64_usize {
                2
            } else {
                if size >= 32_usize { 1 } else { 0 }
            }
        }
    };
    let mut state: Ptr<i32> = memory.reinterpret_cast::<i32>().offset((1) as isize);
    field!(data, rand_type).write(type_);
    field!(data, rand_deg).write({
        let __idx0 = (type_) as usize;
        degrees_19.with(|rc| rc.borrow()[__idx0])
    });
    field!(data, rand_sep).write({
        let __idx0 = (type_) as usize;
        separations_20.with(|rc| rc.borrow()[__idx0])
    });
    field!(data, end_ptr).write(state.offset(
        ({
            let __idx0 = (type_) as usize;
            degrees_19.with(|rc| rc.borrow()[__idx0])
        }) as isize,
    ));
    field!(data, state).write((state).clone());
    {
        srandom_r_17(seed, (data).clone())
    };
    elem!(state, -1_i32).write(if type_ == 0 {
        0
    } else {
        ({ 5_i64 * ((field!(data, rptr).cloned() - (state).clone()) as i64) } + { type_ as i64 })
            as i32
    });
    return 0;
}
thread_local!(
    static degrees_19: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 7, 15, 31, 63])));
);
thread_local!(
    static separations_20: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 3, 1, 3, 1])));
);
pub fn setstate_r_21(mut memory: Ptr<i8>, mut data: Ptr<random_data>) -> i32 {
    let mut old: Ptr<i32> = field!(data, state).cloned();
    elem!(old, -1_i32).write(if field!(data, rand_type).read() == 0 {
        0
    } else {
        ({ 5_i64 * ((field!(data, rptr).cloned() - (old).clone()) as i64) } + {
            field!(data, rand_type).read() as i64
        }) as i32
    });
    let mut state: Ptr<i32> = memory.reinterpret_cast::<i32>().offset((1) as isize);
    let mut type_: i32 = (elem!(state, -1_i32).read()) % 5;
    if type_ < 0 {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    field!(data, rand_type).write(type_);
    field!(data, rand_deg).write({
        let __idx0 = (type_) as usize;
        degrees_22.with(|rc| rc.borrow()[__idx0])
    });
    field!(data, rand_sep).write({
        let __idx0 = (type_) as usize;
        separations_23.with(|rc| rc.borrow()[__idx0])
    });
    if type_ != 0 {
        let mut rear: i32 = (elem!(state, -1_i32).read()) / 5;
        field!(data, rptr).write(state.offset((rear) as isize));
        field!(data, fptr).write(state.offset(
            ((rear
                + ({
                    let __idx0 = (type_) as usize;
                    separations_23.with(|rc| rc.borrow()[__idx0])
                }))
                % ({
                    let __idx0 = (type_) as usize;
                    degrees_22.with(|rc| rc.borrow()[__idx0])
                })) as isize,
        ));
    }
    field!(data, state).write((state).clone());
    field!(data, end_ptr).write(state.offset(
        ({
            let __idx0 = (type_) as usize;
            degrees_22.with(|rc| rc.borrow()[__idx0])
        }) as isize,
    ));
    return 0;
}
thread_local!(
    static degrees_22: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 7, 15, 31, 63])));
);
thread_local!(
    static separations_23: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 3, 1, 3, 1])));
);
thread_local!(
    pub static __cpp2rust_getdate_err_24: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn getdate_25(mut string: Ptr<i8>) -> Ptr<libcc2rs::Tm> {
    let mut error: i32 =
        libcc2rs::c_getdate_r((string).clone(), result_26.with(|v| v.as_pointer()));
    if error != 0 {
        __cpp2rust_getdate_err_24.with(|rc| *rc.borrow_mut() = error);
        return Ptr::<libcc2rs::Tm>::null();
    }
    return result_26.with(|v| v.as_pointer());
}
thread_local!(
    static result_26: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
);
pub fn fgetws_27(mut to: Ptr<i32>, mut size: i32, mut file: Ptr<CFile>) -> Ptr<i32> {
    let mut count: i32 = 0;
    'loop_: while count < (size - 1) {
        let mut c: u32 = libcc2rs::c_fgetwc((file).clone());
        if c == (4294967295_u32) {
            if (count == 0) || ((file).with(|__f| __f.err) as i32 != 0) {
                return Ptr::<i32>::null();
            }
            break;
        }
        elem!(to, count).write(c as i32);
        count.prefix_inc();
        if c == ((10 as i32) as u32) {
            break;
        }
    }
    if size <= 0 {
        return Ptr::<i32>::null();
    }
    elem!(to, count).write(0 as i32);
    return to;
}
pub fn wmempcpy_28(mut to: Ptr<i32>, mut from: Ptr<i32>, mut size: usize) -> Ptr<i32> {
    return libcc2rs::c_wmemcpy((to).clone(), (from).clone(), size).offset((size) as isize);
}
pub fn getwc_unlocked_29(mut stream: Ptr<CFile>) -> u32 {
    return libcc2rs::c_fgetwc((stream).clone());
}
pub fn fgetwc_unlocked_30(mut stream: Ptr<CFile>) -> u32 {
    return libcc2rs::c_fgetwc((stream).clone());
}
pub fn fgetws_unlocked_31(mut to: Ptr<i32>, mut size: i32, mut stream: Ptr<CFile>) -> Ptr<i32> {
    return { fgetws_27(to, size, stream) };
}
pub fn putwc_unlocked_32(mut c: i32, mut stream: Ptr<CFile>) -> u32 {
    return libcc2rs::c_fputwc(c, (stream).clone());
}
pub fn fputwc_unlocked_33(mut c: i32, mut stream: Ptr<CFile>) -> u32 {
    return libcc2rs::c_fputwc(c, (stream).clone());
}
pub fn fputws_unlocked_34(mut from: Ptr<i32>, mut stream: Ptr<CFile>) -> i32 {
    return libcc2rs::c_fputws((from).clone(), (stream).clone());
}
pub fn wctrans_35(mut name: Ptr<i8>) -> Ptr<i32> {
    if {
        let mut __it1 = (name).to_c_string_iterator();
        let mut __it2 = (Ptr::<i8>::from_string_literal(b"tolower")).to_c_string_iterator();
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
    } == 0
    {
        return <Ptr<i32>>::from_int((1) as usize);
    }
    return <Ptr<i32>>::from_int(
        (if {
            let mut __it1 = (name).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"toupper")).to_c_string_iterator();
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
        } == 0
        {
            2_i64
        } else {
            0_i64
        }) as usize,
    );
}
pub fn towctrans_36(mut c: u32, mut mapping: Ptr<i32>) -> u32 {
    'switch: {
        match { mapping.to_int() as i64 } {
            __v if __v == 1_i64 => {
                return libcc2rs::ctype::towlower(c);
            }
            __v if __v == 2_i64 => {
                return libcc2rs::ctype::towupper(c);
            }
            _ => {
                return c;
            }
        }
    };
    0_u32
}
pub fn numbers_37() {
    {
        let mut i: i32 = 0;
        'loop_: while i < 5 {
            'for_body: {
                let data: Value<random_data> = Rc::new(RefCell::new(random_data {
                    fptr: Ptr::<i32>::null(),
                    rptr: Ptr::<i32>::null(),
                    state: Ptr::<i32>::null(),
                    rand_type: 0_i32,
                    rand_deg: 0_i32,
                    rand_sep: 0_i32,
                    end_ptr: Ptr::<i32>::null(),
                }));
                let state: Value<Box<[i8]>> =
                    Rc::new(RefCell::new((0..256).map(|_| 0_i8).collect::<Box<[i8]>>()));
                let other: Value<Box<[i8]>> =
                    Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
                let n: Value<i32> = Rc::new(RefCell::new(0_i32));
                printf!(b"%d:", {
                    initstate_r_18(
                        (42 + i) as u32,
                        state.decay(),
                        {
                            let __idx0 = (i) as usize;
                            sizes_38.with(|rc| rc.borrow()[__idx0])
                        },
                        data.as_pointer(),
                    )
                });
                {
                    let mut j: i32 = 0;
                    'loop_: while j < 70 {
                        'for_body: {
                            {
                                random_r_16(data.as_pointer(), n.as_pointer())
                            };
                        }
                        j.prefix_inc();
                    }
                }
                printf!(b" %d", *n.borrow());
                {
                    initstate_r_18(
                        7_u32,
                        other.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        data.as_pointer(),
                    )
                };
                {
                    random_r_16(data.as_pointer(), n.as_pointer())
                };
                printf!(b" %d", *n.borrow());
                {
                    setstate_r_21(state.decay(), data.as_pointer())
                };
                {
                    random_r_16(data.as_pointer(), n.as_pointer())
                };
                printf!(b" %d", *n.borrow());
                {
                    srandom_r_17(0_u32, data.as_pointer())
                };
                {
                    random_r_16(data.as_pointer(), n.as_pointer())
                };
                printf!(b" %d\n", *n.borrow());
            }
            i.prefix_inc();
        }
    }
    let seed: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u16, 2_u16, 3_u16])));
    libcc2rs::c_seed48(seed.decay());
    printf!(b"%ld", libcc2rs::c_lrand48());
    let mut old: Ptr<u16> = libcc2rs::c_seed48(seed.decay());
    printf!(
        b" %d %d %d %ld\n",
        (elem!(old, 0).read()) as i32,
        (elem!(old, 1).read()) as i32,
        (elem!(old, 2).read()) as i32,
        libcc2rs::c_lrand48()
    );
    let end: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    printf!(
        b"%lld %s %llu\n",
        libcc2rs::c_strtol(
            Ptr::<i8>::from_string_literal(b"-77x"),
            end.as_pointer(),
            10
        ),
        { (*end.borrow()).clone() },
        libcc2rs::c_strtoul(
            Ptr::<i8>::from_string_literal(b"0xff"),
            Ptr::<Ptr<i8>>::null(),
            0
        )
    );
}
thread_local!(
    static sizes_38: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        8_usize, 32_usize, 64_usize, 128_usize, 256_usize,
    ])));
);
pub fn on_39(mut s: i32) {
    printf!(b"signal %d\n", s);
}
pub fn signals_40() {
    let a: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    let b: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    let c: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    {
        sigemptyset_4(a.as_pointer())
    };
    {
        sigemptyset_4(b.as_pointer())
    };
    {
        sigaddset_5(a.as_pointer(), 1)
    };
    {
        sigaddset_5(a.as_pointer(), 2)
    };
    {
        sigaddset_5(b.as_pointer(), 2)
    };
    {
        sigaddset_5(b.as_pointer(), 3)
    };
    printf!(b"%d %d", { sigisemptyset_7(a.as_pointer(),) }, {
        sigandset_8(c.as_pointer(), a.as_pointer(), b.as_pointer())
    });
    {
        let mut i: i32 = 1;
        'loop_: while i < 5 {
            'for_body: {
                printf!(b" %d", { sigismember_6(c.as_pointer(), i,) });
            }
            i.prefix_inc();
        }
    }
    ({ sigorset_9(c.as_pointer(), a.as_pointer(), b.as_pointer()) });
    {
        let mut i: i32 = 1;
        'loop_: while i < 5 {
            'for_body: {
                printf!(b" %d", { sigismember_6(c.as_pointer(), i,) });
            }
            i.prefix_inc();
        }
    }
    ({ sigemptyset_4(c.as_pointer()) });
    printf!(b" %d\n", { sigisemptyset_7(c.as_pointer(),) });
    printf!(
        b"%d",
        (({ sigset_14(10, FnPtr::<fn(i32)>::new(on_39),) }).is_null()) as i32
    );
    libcc2rs::raise_signal(10);
    printf!(
        b"%d\n",
        (({ sigset_14(10, <FnPtr<fn(i32)>>::from_int((2) as usize),) })
            == FnPtr::<fn(i32)>::new(on_39)) as i32
    );
    libcc2rs::raise_signal(10);
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"held")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(
        b"%d\n",
        (({ sigset_14(10, FnPtr::<fn(i32)>::new(on_39),) })
            == (<FnPtr<fn(i32)>>::from_int((2) as usize))) as i32
    );
    printf!(
        b"%d\n",
        (({ sigset_14(99, FnPtr::<fn(i32)>::new(on_39),) })
            == (<FnPtr<fn(i32)>>::from_int((-1_i32) as usize))) as i32
    );
    let s: Value<stack_t> = <Value<stack_t>>::default();
    let o: Value<stack_t> = <Value<stack_t>>::default();
    printf!(
        b"%d %d\n",
        { sigaltstack_13(Ptr::<stack_t>::null(), o.as_pointer(),) },
        0
    );
    (*s.borrow_mut()).ss_sp = libcc2rs::c_malloc(65536_usize);
    (*s.borrow_mut()).ss_size = 65536_usize;
    (*s.borrow_mut()).ss_flags = 0;
    printf!(b"%d", {
        sigaltstack_13(s.as_pointer(), Ptr::<stack_t>::null())
    });
    printf!(b" %d", {
        sigaltstack_13(Ptr::<stack_t>::null(), o.as_pointer())
    });
    printf!(
        b" %d %zu %d",
        ({ { (*o.borrow()).ss_sp.clone() } } == { { (*s.borrow()).ss_sp.clone() } }) as i32,
        { (*o.borrow()).ss_size },
        { (*o.borrow()).ss_flags }
    );
    (*s.borrow_mut()).ss_size = 10_usize;
    printf!(
        b" %d %d",
        { sigaltstack_13(s.as_pointer(), Ptr::<stack_t>::null(),) },
        ((libcc2rs::cpp2rust_errno().read()) == libc::ENOMEM) as i32
    );
    (*s.borrow_mut()).ss_flags = 2_i32;
    printf!(b" %d\n", {
        sigaltstack_13(s.as_pointer(), o.as_pointer())
    });
    libcc2rs::c_fflush(libcc2rs::c_stdout());
    libcc2rs::c_dup2(1, 2);
    let info: Value<siginfo_t_struct> = Rc::new(RefCell::new(siginfo_t_struct {
        si_signo: 0,
        si_errno: 0_i32,
        si_code: 0_i32,
        si_pid: 0_i32,
        si_uid: 0 as ::libc::uid_t,
        si_status: 0_i32,
        si_addr: AnyPtr::default(),
        si_value: <sigval>::default(),
        si_band: 0_i64,
        si_fd: 0_i32,
        si_timerid: 0_i32,
        si_overrun: 0_i32,
        __pad: Box::<[_]>::from([0; 17]),
    }));
    (*info.borrow_mut()).si_signo = 11;
    (*info.borrow_mut()).si_code = 1_i32;
    (*info.borrow_mut()).si_addr = <AnyPtr>::from_int((4660) as usize);
    {
        psiginfo_15(info.as_pointer(), Ptr::<i8>::from_string_literal(b"a"))
    };
    (*info.borrow_mut()).si_signo = 17;
    (*info.borrow_mut()).si_code = 1_i32;
    (*info.borrow_mut()).si_pid = 5;
    (*info.borrow_mut()).si_uid = 6 as ::libc::uid_t;
    (*info.borrow_mut()).si_status = 7;
    {
        psiginfo_15(info.as_pointer(), Ptr::<i8>::null())
    };
    (*info.borrow_mut()).si_signo = 36;
    (*info.borrow_mut()).si_code = -1_i32;
    {
        psiginfo_15(info.as_pointer(), Ptr::<i8>::from_string_literal(b""))
    };
    (*info.borrow_mut()).si_signo = 60;
    (*info.borrow_mut()).si_code = 77;
    {
        psiginfo_15(info.as_pointer(), Ptr::<i8>::from_string_literal(b"b"))
    };
    (*info.borrow_mut()).si_signo = 80;
    {
        psiginfo_15(info.as_pointer(), Ptr::<i8>::from_string_literal(b"c"))
    };
    (*info.borrow_mut()).si_signo = 8;
    (*info.borrow_mut()).si_code = 6;
    (*info.borrow_mut()).si_addr = AnyPtr::default();
    {
        psiginfo_15(info.as_pointer(), Ptr::<i8>::from_string_literal(b"d"))
    };
}
pub fn wide_41() {
    printf!(
        b"%lc%lc%lc %d\n",
        {
            towctrans_36((97 as i32) as u32, {
                wctrans_35(Ptr::<i8>::from_string_literal(b"toupper"))
            })
        },
        {
            towctrans_36((66 as i32) as u32, {
                wctrans_35(Ptr::<i8>::from_string_literal(b"tolower"))
            })
        },
        { towctrans_36((99 as i32) as u32, Ptr::<i32>::null(),) },
        (({ wctrans_35(Ptr::<i8>::from_string_literal(b"x"),) }).is_null()) as i32
    );
    let w: Value<Box<[i32]>> = Rc::new(RefCell::new((0..9).map(|_| 0_i32).collect::<Box<[i32]>>()));
    ({
        wmempcpy_28(
            w.decay(),
            Ptr::<i32>::from_string_literal(&[
                97 as i32, 98 as i32, 99 as i32, 100 as i32, 0 as i32,
            ]),
            3_usize,
        )
    })
    .write(0);
    printf!(b"%ls\n", w.decay());
    let text: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let size: Value<usize> = Rc::new(RefCell::new(0_usize));
    let mut f: Ptr<CFile> = libcc2rs::c_open_wmemstream(text.as_pointer(), size.as_pointer());
    libcc2rs::c_fputws(
        Ptr::<i32>::from_string_literal(&[
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ]),
        (f).clone(),
    );
    libcc2rs::c_fflush((f).clone());
    printf!(b"%ls %zu", (*text.borrow()).clone(), *size.borrow());
    libcc2rs::c_fwprintf(
        (f).clone(),
        Ptr::<i32>::from_string_literal(&[
            32 as i32, 37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32,
            0 as i32,
        ]),
        &Box::<[VaArg]>::from([
            (42).into(),
            (Ptr::<i32>::from_string_literal(&[120 as i32, 121 as i32, 122 as i32, 0 as i32]))
                .into(),
        ]),
    );
    {
        putwc_unlocked_32(33 as i32, (f).clone())
    };
    libcc2rs::c_fclose((f).clone());
    printf!(
        b" [%ls] %zu %zu\n",
        (*text.borrow()).clone(),
        *size.borrow(),
        libcc2rs::wide(&(*text.borrow())).len()
    );
    libcc2rs::c_free({ (*text.borrow()).to_any() });
    f = libcc2rs::c_tmpfile();
    {
        fputwc_unlocked_33(113 as i32, (f).clone())
    };
    {
        fputws_unlocked_34(
            Ptr::<i32>::from_string_literal(&[
                114 as i32, 115 as i32, 10 as i32, 116 as i32, 0 as i32,
            ]),
            (f).clone(),
        )
    };
    (f).with_mut(|__f| __f.rewind());
    printf!(b"%lc", { getwc_unlocked_29((f).clone(),) });
    {
        fgetws_unlocked_31(w.decay(), 9, (f).clone())
    };
    printf!(b"%ls%lc", w.decay(), { fgetwc_unlocked_30((f).clone(),) });
    printf!(
        b"%d\n",
        (({ getwc_unlocked_29((f).clone(),) }) == (4294967295_u32)) as i32
    );
    libcc2rs::c_fclose((f).clone());
}
pub fn dates_42() {
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/maskXXXXXX\0")));
    let mut fd: i32 = libcc2rs::c_mkstemp(name.decay());
    libcc2rs::c_dprintf(
        fd,
        Ptr::<i8>::from_string_literal(b"%%Y-%%m-%%d %%H:%%M\n%%d.%%m.%%Y\n"),
        &Box::<[VaArg]>::from([]),
    );
    FdRegistry::close(fd);
    libcc2rs::c_unsetenv(Ptr::<i8>::from_string_literal(b"DATEMSK"));
    printf!(
        b"%d",
        (({ getdate_25(Ptr::<i8>::from_string_literal(b"x"),) }).is_null()) as i32
    );
    printf!(b" %d\n", __cpp2rust_getdate_err_24.with(|rc| *rc.borrow()));
    libcc2rs::c_setenv(Ptr::<i8>::from_string_literal(b"DATEMSK"), name.decay(), 1);
    libcc2rs::c_setenv(
        Ptr::<i8>::from_string_literal(b"TZ"),
        Ptr::<i8>::from_string_literal(b"UTC"),
        1,
    );
    let mut t: Ptr<libcc2rs::Tm> =
        { getdate_25(Ptr::<i8>::from_string_literal(b"2031-02-03 04:05")) };
    printf!(
        b"%d-%d-%d %d:%d %d\n",
        field!(t, tm_year).read(),
        field!(t, tm_mon).read(),
        field!(t, tm_mday).read(),
        field!(t, tm_hour).read(),
        field!(t, tm_min).read(),
        field!(t, tm_wday).read()
    );
    let r: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d %d",
        libcc2rs::c_getdate_r(Ptr::<i8>::from_string_literal(b"3.4.2030"), r.as_pointer()),
        { (*r.borrow()).tm_year }
    );
    printf!(
        b" %d\n",
        libcc2rs::c_getdate_r(Ptr::<i8>::from_string_literal(b"nonsense"), r.as_pointer())
    );
    match (name.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn files_43() {
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/versXXXXXX\0")));
    libcc2rs::c_mkdtemp(dir.decay());
    libcc2rs::c_chdir(dir.decay());
    let mut names: [Ptr<i8>; 6] = [
        Ptr::<i8>::from_string_literal(b"f10"),
        Ptr::<i8>::from_string_literal(b"f9"),
        Ptr::<i8>::from_string_literal(b"f1"),
        Ptr::<i8>::from_string_literal(b"f09"),
        Ptr::<i8>::from_string_literal(b"a2.10"),
        Ptr::<i8>::from_string_literal(b"a2.9"),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                libcc2rs::c_fclose(
                    match CFile::open(
                        &(names[(i) as usize]).to_c_u8_bytes(),
                        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
                    ) {
                        Some(__f) => Ptr::alloc(__f),
                        None => Ptr::null(),
                    },
                );
            }
            i.prefix_inc();
        }
    }
    let list: Value<Ptr<Ptr<libcc2rs::Dirent>>> =
        Rc::new(RefCell::new(Ptr::<Ptr<libcc2rs::Dirent>>::null()));
    let mut n: i32 = libcc2rs::c_scandir(
        Ptr::<i8>::from_string_literal(b"."),
        list.as_pointer(),
        FnPtr::<fn(Ptr<libcc2rs::Dirent>) -> i32>::null(),
        FnPtr::<fn(Ptr<Ptr<libcc2rs::Dirent>>, Ptr<Ptr<libcc2rs::Dirent>>) -> i32>::new(
            versionsort_pointer_44,
        ),
    );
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
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                match (names[(i) as usize]).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
                    Ok(()) => 0,
                    Err(__e) => {
                        libcc2rs::cpp2rust_errno().write(__e as i32);
                        -1
                    }
                };
            }
            i.prefix_inc();
        }
    }
    match (dir.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    let p: Value<libcc2rs::Passwd> = Rc::new(RefCell::new({
        let mut __record: libcc2rs::Passwd = Default::default();
        __record.pw_name = Ptr::<i8>::from_string_literal(b"joe");
        __record.pw_passwd = Ptr::<i8>::from_string_literal(b"x");
        __record.pw_uid = 10 as ::libc::uid_t;
        __record.pw_gid = 20_u32;
        __record.pw_gecos = Ptr::<i8>::from_string_literal(b"Joe: X");
        __record.pw_dir = Ptr::<i8>::from_string_literal(b"/home/joe");
        __record.pw_shell = Ptr::<i8>::from_string_literal(b"/bin/sh");
        __record
    }));
    printf!(
        b"%d\n",
        libcc2rs::c_putpwent(p.as_pointer(), libcc2rs::c_stdout())
    );
    (*p.borrow_mut()).pw_name = Ptr::<i8>::from_string_literal(b"a:b");
    printf!(
        b"%d %d\n",
        libcc2rs::c_putpwent(p.as_pointer(), libcc2rs::c_stdout()),
        ((libcc2rs::cpp2rust_errno().read()) == libc::EINVAL) as i32
    );
    (*p.borrow_mut()).pw_name = Ptr::<i8>::from_string_literal(b"+nis");
    (*p.borrow_mut()).pw_passwd = Ptr::<i8>::null();
    (*p.borrow_mut()).pw_gecos = Ptr::<i8>::null();
    libcc2rs::c_putpwent(p.as_pointer(), libcc2rs::c_stdout());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        numbers_37()
    };
    {
        wide_41()
    };
    {
        dates_42()
    };
    {
        files_43()
    };
    {
        signals_40()
    };
    return 0;
}
pub fn versionsort_pointer_44(
    mut arg0: Ptr<Ptr<libcc2rs::Dirent>>,
    mut arg1: Ptr<Ptr<libcc2rs::Dirent>>,
) -> i32 {
    return libcc2rs::c_versionsort((arg0).clone(), (arg1).clone());
}
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_actions_1.with(|_| ());
    let _ = __cpp2rust_getdate_err_24.with(|_| ());
}
