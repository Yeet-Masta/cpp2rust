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
    if save != 0 {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        let __rhs = {
            let (__mask, __error) = libcc2rs::signal_mask(-1_i32, 0_u64);
            (error.as_pointer()).write(__error);
            __mask
        };
        field!(env, __saved_mask).write(__rhs);
    }
    return array_field_ptr!(env, __target);
}
pub fn longjmp_1(mut env: Ptr<__jmp_buf_tag>, mut value: i32) {
    if field!(env, __mask_was_saved).read() != 0 {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        {
            let (__mask, __error) = libcc2rs::signal_mask(2, field!(env, __saved_mask).read());
            (error.as_pointer()).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        array_elem!(env, __target, 0).read(),
        array_elem!(env, __target, 1).read(),
        value,
    );
}
thread_local!(
    pub static jb_2: Value<Box<[__jmp_buf_tag]>> = Rc::new(RefCell::new(
        (0..1)
            .map(|_| <__jmp_buf_tag>::default())
            .collect::<Box<[__jmp_buf_tag]>>(),
    ));
);
thread_local!(
    pub static kb_3: Value<Box<[__jmp_buf_tag]>> = Rc::new(RefCell::new(
        (0..1)
            .map(|_| <__jmp_buf_tag>::default())
            .collect::<Box<[__jmp_buf_tag]>>(),
    ));
);
pub fn back_4(mut n: i32) {
    {
        longjmp_1(jb_2.with(|v| v.decay()), n)
    };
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
                    if __jumps.enters(1) {
                        goto!('__setjmp_2);
                    }
                    if __jumps.enters(2) {
                        goto!('__setjmp_3);
                    }
                    if __jumps.enters(3) {
                        goto!('__setjmp_4);
                    }
                    if __jumps.enters(4) {
                        goto!('__setjmp_5);
                    }
                }
                '__setjmp_1: {
                    {
                        let mut r: i32 =
                            __jumps.set(0, { __cpp2rust_save_mask_0(jb_2.with(|v| v.decay()), 0) });
                        if r != 0 {
                            printf!(b"if %d\n", r);
                        } else {
                            {
                                back_4(3)
                            };
                        }
                    }
                }
                '__setjmp_2: {
                    {
                        let mut r: i32 =
                            __jumps.set(1, { __cpp2rust_save_mask_0(jb_2.with(|v| v.decay()), 0) });
                        switch!(match r {
                            __v if __v == 0 => {
                                {
                                    back_4(4)
                                };
                                break;
                            }
                            __v if __v == 4 => {
                                printf!(b"switch %d\n", r);
                                break;
                            }
                            _ => {
                                printf!(b"no\n");
                            }
                        })
                    };
                }
                '__setjmp_3: {
                    'loop_: loop {
                        let mut r: i32 =
                            __jumps.set(2, { __cpp2rust_save_mask_0(jb_2.with(|v| v.decay()), 0) });
                        if !(r != 0) {
                            break;
                        }
                        printf!(b"while %d\n", r);
                        if r == 1 {
                            break;
                        }
                        ({ back_4(r - 1) });
                    }
                    if (*n_5.with(Value::clone).borrow_mut()).postfix_inc() == 0 {
                        {
                            back_4(2)
                        };
                    }
                }
                '__setjmp_4: {
                    {
                        let mut k: i32 = 5;
                        if __jumps.set(3, { __cpp2rust_save_mask_0(kb_3.with(|v| v.decay()), 0) })
                            == 0
                        {
                            printf!(b"first\n");
                            {
                                longjmp_1(kb_3.with(|v| v.decay()), 1)
                            };
                        } else {
                            printf!(b"init %d\n", ::std::hint::black_box(k));
                        }
                    }
                }
                '__setjmp_5: {
                    {
                        let mut r: i32 =
                            __jumps.set(4, { __cpp2rust_save_mask_0(jb_2.with(|v| v.decay()), 0) });
                        'loop_: while r < 3 {
                            'for_body: {
                                printf!(b"for %d\n", r);
                                if r == 0 {
                                    {
                                        back_4(2)
                                    };
                                }
                            }
                            r.prefix_inc();
                        }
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
    0
}
thread_local!(
    static n_5: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn __cpp2rust_init_globals() {
    let _ = jb_2.with(|_| ());
    let _ = kb_3.with(|_| ());
}
