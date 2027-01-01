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
pub struct __jmp_buf_tag {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub __target: Box<[u64]>,
    #[offset(16)]
    pub __mask_was_saved: i32,
    #[offset(24)]
    pub __saved_mask: u64,
}
pub fn __cpp2rust_save_mask_0(mut env: Ptr<__jmp_buf_tag>, mut save: i32) -> Ptr<u64> {
    field!(env, __mask_was_saved).write(save);
    if (save != 0) {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        let __rhs = {
            let (__mask, __error) = libcc2rs::signal_mask((-1_i32), (0_u64));
            (error.as_pointer()).write(__error);
            __mask
        };
        field!(env, __saved_mask).write(__rhs);
    }
    return array_field_ptr!(env, __target);
}
pub fn longjmp_1(mut env: Ptr<__jmp_buf_tag>, mut value: i32) {
    if (field!(env, __mask_was_saved).read() != 0) {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        {
            let (__mask, __error) = libcc2rs::signal_mask((2), (field!(env, __saved_mask).read()));
            (error.as_pointer()).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        (array_elem!(env, __target, 0).read()),
        (array_elem!(env, __target, 1).read()),
        (value),
    );
}
pub fn siglongjmp_2(mut env: Ptr<__jmp_buf_tag>, mut value: i32) {
    ({ longjmp_1((env).clone(), value) });
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct __sigset_t_struct {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __val: Box<[u64]>,
}
pub fn sigemptyset_3(mut set: Ptr<__sigset_t_struct>) -> i32 {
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
pub fn sigismember_4(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if ((sig < 1) || (sig > 64)) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    return ((({ array_elem!(set, __val, 0).read() } >> { (sig - 1) }) & 1_u64) as i32);
}
pub fn pthread_sigmask_5(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let error: Value<i32> = Rc::new(RefCell::new(0));
    let mut mask: u64 = {
        let (__mask, __error) = libcc2rs::signal_mask(
            (if !(set).is_null() { how } else { -1_i32 }),
            (if !(set).is_null() {
                array_elem!(set, __val, 0).read()
            } else {
                0_u64
            }),
        );
        (error.as_pointer()).write(__error);
        __mask
    };
    if ((!((*error.borrow()) != 0)) && (!(old).is_null())) {
        ({ sigemptyset_3((old).clone()) });
        array_elem!(old, __val, 0).write(mask);
    }
    return (*error.borrow());
}
pub fn sigprocmask_6(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let mut error: i32 = ({ pthread_sigmask_5(how, (set).clone(), (old).clone()) });
    if (error != 0) {
        libcc2rs::cpp2rust_errno().write(error);
        return -1_i32;
    }
    return 0;
}
thread_local!(
    pub static env_7: Value<Box<[__jmp_buf_tag]>> = Rc::new(RefCell::new(
        (0..1)
            .map(|_| <__jmp_buf_tag>::default())
            .collect::<Box<[__jmp_buf_tag]>>(),
    ));
);
thread_local!(
    pub static senv_8: Value<Box<[__jmp_buf_tag]>> = Rc::new(RefCell::new(
        (0..1)
            .map(|_| <__jmp_buf_tag>::default())
            .collect::<Box<[__jmp_buf_tag]>>(),
    ));
);
pub fn deep_9(mut n: i32) {
    if (n == 0) {
        ({ longjmp_1(env_7.with(|v| v.decay()), 7) });
    }
    ({ deep_9((n - 1)) });
}
pub fn simple_10() -> i32 {
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                }
                '__setjmp_1: {
                    *r.borrow_mut() = __jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(env_7.with(|v| v.decay()), 0) }),
                    );
                    if ((*r.borrow()) != 0) {
                        return ::libcc2rs::Flow::Return(((*r.borrow()) + 100));
                    }
                    ({ deep_9(5) });
                    return ::libcc2rs::Flow::Return(0);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn counted_11() -> i32 {
    let count: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    *count.borrow_mut() = 0;
                }
                '__setjmp_1: {
                    'switch: {
                        match {
                            __jumps.set(
                                0,
                                ({ __cpp2rust_save_mask_0(env_7.with(|v| v.decay()), 0) }),
                            )
                        } {
                            __v if __v == 0 => {
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"zero")).to_c_u8_bytes();
                                    __bytes.push(b'\n');
                                    match libcc2rs::c_stdout().write_stream(&__bytes)
                                        == __bytes.len()
                                    {
                                        true => 0,
                                        false => -1,
                                    }
                                };
                                break 'switch;
                            }
                            __v if __v == 1 => {
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"one")).to_c_u8_bytes();
                                    __bytes.push(b'\n');
                                    match libcc2rs::c_stdout().write_stream(&__bytes)
                                        == __bytes.len()
                                    {
                                        true => 0,
                                        false => -1,
                                    }
                                };
                                break 'switch;
                            }
                            _ => {
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"more")).to_c_u8_bytes();
                                    __bytes.push(b'\n');
                                    match libcc2rs::c_stdout().write_stream(&__bytes)
                                        == __bytes.len()
                                    {
                                        true => 0,
                                        false => -1,
                                    }
                                };
                                break 'switch;
                            }
                        }
                    };
                    if (::libcc2rs::VolatileAccess::new().get({ (*count.borrow()) }) < 3) {
                        let mut c: i32 =
                            ::libcc2rs::VolatileAccess::new().get({ (*count.borrow()) });
                        {
                            let __rhs = ::std::hint::black_box((c + 1));
                            let __access = ::libcc2rs::VolatileAccess::new();
                            (*count.borrow_mut()) = __rhs
                        };
                        ({ longjmp_1(env_7.with(|v| v.decay()), c) });
                    }
                    return ::libcc2rs::Flow::Return(
                        ::libcc2rs::VolatileAccess::new().get({ (*count.borrow()) }),
                    );
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn in_loop_12() -> i32 {
    let total: Value<i32> = Rc::new(RefCell::new(0_i32));
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    *total.borrow_mut() = 0;
                    *i.borrow_mut() = 0;
                }
                '__l0: {
                    if !(::libcc2rs::VolatileAccess::new().get({ (*i.borrow()) }) < 4) {
                        goto!('__l2);
                    }
                }
                '__setjmp_1: {
                    if (__jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(env_7.with(|v| v.decay()), 0) }),
                    ) == 0)
                    {
                        if ((::libcc2rs::VolatileAccess::new().get({ (*i.borrow()) }) % 2) != 0) {
                            ({ longjmp_1(env_7.with(|v| v.decay()), 1) });
                        }
                        (*total.borrow_mut()) += 10;
                    } else {
                        (*total.borrow_mut()) += 1;
                        goto!('__l1);
                    }
                    (*total.borrow_mut()) += 100;
                }
                '__l1: {
                    ::libcc2rs::VolatileAccess::new().get({
                        let __value = (*i.borrow_mut()).postfix_inc();
                        __value
                    });
                    goto!('__l0);
                }
                '__l2: {
                    return ::libcc2rs::Flow::Return((*total.borrow()));
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct error {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(1)]
    pub buf: Box<[__jmp_buf_tag]>,
    #[offset(32)]
    #[byte_size(8)]
    pub msg: Ptr<i8>,
}
pub fn fail_13(mut e: Ptr<error>, mut m: Ptr<i8>) {
    field!(e, msg).write((m).clone());
    ({ longjmp_1(array_field_ptr!(e, buf), 1) });
}
pub fn parse_14(mut e: Ptr<error>, mut s: Ptr<i8>) -> i32 {
    let mut v: i32 = 0;
    if !((s.read()) != 0) {
        ({ fail_13((e).clone(), Ptr::<i8>::from_string_literal(b"empty")) });
    }
    'loop_: while ((s.read()) != 0) {
        if ((((s.read()) as i32) < ('0' as i32)) || (((s.read()) as i32) > ('9' as i32))) {
            ({ fail_13((e).clone(), Ptr::<i8>::from_string_literal(b"digit")) });
        }
        v = ({ (v * 10) } + { (((s.postfix_inc().read()) as i32) - ('0' as i32)) });
    }
    return v;
}
pub fn nested_15(mut s: Ptr<i8>) -> i32 {
    let outer: Value<error> = <Value<error>>::default();
    let inner: Value<error> = <Value<error>>::default();
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    if __jumps.enters(1) {
                        goto!('__setjmp_2);
                    };
                }
                '__setjmp_1: {
                    if (__jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(array_field_ptr!(outer.as_pointer(), buf), 0) }),
                    ) != 0)
                    {
                        printf!(b"outer %s\n", { (*outer.borrow()).msg.clone() });
                        return ::libcc2rs::Flow::Return(-1_i32);
                    }
                }
                '__setjmp_2: {
                    if !(__jumps.set(
                        1,
                        ({ __cpp2rust_save_mask_0(array_field_ptr!(inner.as_pointer(), buf), 0) }),
                    ) != 0)
                    {
                        let mut v: i32 = ({ parse_14((inner.as_pointer()), (s).clone()) });
                        printf!(b"value %d\n", v);
                        return ::libcc2rs::Flow::Return(v);
                    }
                    printf!(b"inner %s\n", { (*inner.borrow()).msg.clone() });
                    ({
                        fail_13(
                            (outer.as_pointer()),
                            Ptr::<i8>::from_string_literal(b"again"),
                        )
                    });
                    return ::libcc2rs::Flow::Return(0);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn handler_16(mut s: i32) {
    ({ siglongjmp_2(senv_8.with(|v| v.decay()), s) });
}
pub fn from_signal_17() -> i32 {
    let s: Value<i32> = Rc::new(RefCell::new(0_i32));
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    libcc2rs::set_signal_handler((10), (FnPtr::<fn(i32)>::new(handler_16)));
                }
                '__setjmp_1: {
                    *s.borrow_mut() = __jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(senv_8.with(|v| v.decay()), 1) }),
                    );
                    if ((*s.borrow()) == 0) {
                        libcc2rs::raise_signal((10));
                        return ::libcc2rs::Flow::Return(-1_i32);
                    };
                    ({ sigprocmask_6(0, Ptr::<__sigset_t_struct>::null(), (set.as_pointer())) });
                    return ::libcc2rs::Flow::Return(
                        ((((*s.borrow()) == 10)
                            && (!(({ sigismember_4((set.as_pointer()), 10) }) != 0)))
                            as i32),
                    );
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn loops_18() -> i32 {
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                }
                '__setjmp_1: {
                    'loop_: while (__jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(env_7.with(|v| v.decay()), 0) }),
                    ) < 3)
                    {
                        ({
                            longjmp_1(env_7.with(|v| v.decay()), {
                                (*(*n_19.with(Value::clone).borrow_mut()).prefix_inc())
                            })
                        });
                    }
                    return ::libcc2rs::Flow::Return(9);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    static n_19: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn none_20() {
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<()>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                }
                '__setjmp_1: {
                    if (__jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(env_7.with(|v| v.decay()), 0) }),
                    ) != 0)
                    {
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"back")).to_c_u8_bytes();
                            __bytes.push(b'\n');
                            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                                true => 0,
                                false => -1,
                            }
                        };
                        return ::libcc2rs::Flow::Return(());
                    }
                    ({ longjmp_1(env_7.with(|v| v.decay()), 0) });
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<()>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    printf!(b"%d\n", ({ simple_10() }));
                    printf!(b"%d\n", ({ counted_11() }));
                    printf!(b"%d\n", ({ in_loop_12() }));
                    ({ nested_15(Ptr::<i8>::from_string_literal(b"12")) });
                    ({ nested_15(Ptr::<i8>::from_string_literal(b"")) });
                    ({ nested_15(Ptr::<i8>::from_string_literal(b"1x")) });
                    printf!(b"%d\n", ({ from_signal_17() }));
                    printf!(b"%d\n", ({ loops_18() }));
                    ({ none_20() });
                }
                '__setjmp_1: {
                    if (__jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(env_7.with(|v| v.decay()), 0) }),
                    ) != 0)
                    {
                        libcc2rs::cpp2rust_exit((0));
                    }
                    ({ deep_9(2) });
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            _ => unreachable!(),
        }
    }
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = env_7.with(|_| ());
    let _ = senv_8.with(|_| ());
}
