extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    if (env.with(|__s| __s.__mask_was_saved) != 0) {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        {
            let (__mask, __error) = libcc2rs::signal_mask((2), (env.with(|__s| __s.__saved_mask)));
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
libcc2rs::shared_static!(
    pub static env_2: Value<Box<[__jmp_buf_tag]>> = Rc::new(RefCell::new(
        (0..1)
            .map(|_| <__jmp_buf_tag>::default())
            .collect::<Box<[__jmp_buf_tag]>>(),
    ));
);
pub fn run_3(mut x: i32) -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let mut _dtor_s = None;
    let v: Value<CxxVector<i32>> = Rc::new(RefCell::new(CxxVector::zero_init()));
    let mut _dtor_v = None;
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    *s.borrow_mut() = {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"local")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    };
                    _dtor_s = Some(DestroyGuard::new(&s));
                    *v.borrow_mut() = {
                        let __v: Value<CxxVector<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        CxxVector::construct(
                            (__v.as_pointer()),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay()),
                                2,
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                    _dtor_v = Some(DestroyGuard::new(&v));
                }
                '__setjmp_1: {
                    *r.borrow_mut() = __jumps.set(
                        0,
                        ({ __cpp2rust_save_mask_0(env_2.with(|v| v.decay()), 0) }),
                    );
                    {
                        (*s.borrow_mut()).append_chars(&[('!' as i8)]);
                    };
                    CxxVector::push_back((v.as_pointer()).bind_lvalue(), ({ (*r.borrow()) }));
                    if ((*r.borrow()) < x) {
                        ({ longjmp_1(env_2.with(|v| v.decay()), { ((*r.borrow()) + 1) }) });
                    }
                    {
                        {
                            match (
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&(*s.borrow()))))
                                    });
                                    libcc2rs::cout()
                                },
                                { (((*v.borrow()).size()) as u64) },
                            ) {
                                (__tmp_0, mut __tmp_1) => {
                                    __tmp_0.with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                                }
                            };
                            {
                                libcc2rs::cout()
                                    .with_mut(|__v: &mut Stream| __v.put(({ (*r.borrow()) })));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                        }
                    };
                    return ::libcc2rs::Flow::Return((*r.borrow()));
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        {
            let mut __tmp_2 = { ({ run_3(3) }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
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
                            ({ __cpp2rust_save_mask_0(env_2.with(|v| v.decay()), 0) }),
                        ) == 0)
                        {
                            ::libcc2rs::throw(Ptr::alloc(5), "int", [("i", |__p| Box::new(__p))]);
                        }
                    }
                });
                ::libcc2rs::Flow::Next
            }) {
                None => {}
                Some(::libcc2rs::Flow::Next) => break,
                _ => unreachable!(),
            }
        }
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut e: i32 = (__thrown.read());
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((e)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = env_2.with(|_| ());
}
