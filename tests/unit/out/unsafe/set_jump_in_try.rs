#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __jmp_buf_tag {
    pub __target: [u64; 2],
    pub __mask_was_saved: i32,
    pub __saved_mask: u64,
}
pub unsafe fn __cpp2rust_save_mask_0(mut env: *mut __jmp_buf_tag, mut save: i32) -> *mut u64 {
    (*env).__mask_was_saved = save;
    if save != 0 {
        let mut error: i32 = 0;
        (*env).__saved_mask = {
            let (__mask, __error) = libcc2rs::signal_mask(-1_i32, 0_u64);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    return (*env).__target.as_mut_ptr();
}
pub unsafe fn longjmp_1(mut env: *mut __jmp_buf_tag, mut value: i32) {
    if (*env).__mask_was_saved != 0 {
        let mut error: i32 = 0;
        {
            let (__mask, __error) = libcc2rs::signal_mask(2, (*env).__saved_mask);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        (*env).__target[(0) as usize],
        (*env).__target[(1) as usize],
        value,
    );
}
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut env_3: std::cell::LazyCell<[__jmp_buf_tag; 1]> =
    std::cell::LazyCell::new(|| unsafe { [<__jmp_buf_tag>::default(); 1] });
pub unsafe fn run_4(mut x: i32) -> i32 {
    let mut s: Vec<libc::c_char> = vec![0];
    let mut _dtor_s = None;
    let mut v: CxxVector<i32> = ZeroInitialization::zero_init();
    let mut _dtor_v = None;
    let mut r: i32 = 0_i32;
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    s = std::slice::from_raw_parts(
                        c"local".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"local".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec();
                    _dtor_s = Some(DestroyGuard::new(&raw mut s));
                    v = {
                        let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                        Constructor::construct(
                            &raw mut __v,
                            (
                                (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                                    .bind_parameter_object(),
                            ),
                        );
                        __v
                    };
                    _dtor_v = Some(DestroyGuard::new(&raw mut v));
                }
                '__setjmp_1: {
                    r = __jumps.set_unsafe(
                        0,
                        __cpp2rust_save_mask_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_3)).as_mut_ptr(),
                            0,
                        ),
                    );
                    {
                        (s).append_chars(&['!' as libc::c_char]);
                    };
                    CxxVector::push_back((&mut v).bind_lvalue(), r);
                    if (r) < (x) {
                        longjmp_1(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_3)).as_mut_ptr(),
                            (r) + (1),
                        );
                    }
                    {
                        {
                            match ({
                                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&s));
                                &raw mut (*libcc2rs::cout_unsafe())
                            } as *mut Stream,)
                            {
                                (__tmp_0,) => {
                                    (*__tmp_0).put(((v).size()) as u64);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(r);
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                        }
                    };
                    return ::libcc2rs::Flow::Return(r);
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
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        {
            let mut __tmp_1 = { run_4(3) };
            (*libcc2rs::cout_unsafe()).put(__tmp_1);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let __jumps = ::libcc2rs::JumpFrame::new();
        loop {
            match __jumps.run::<()>(|| unsafe {
                goto_block!({
                    '__entry: {
                        if __jumps.enters(0) {
                            goto!('__setjmp_1);
                        }
                    }
                    '__setjmp_1: {
                        if (__jumps.set_unsafe(
                            0,
                            __cpp2rust_save_mask_0(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut env_3))
                                    .as_mut_ptr(),
                                0,
                            ),
                        )) == (0)
                        {
                            ::libcc2rs::throw_unsafe(
                                Box::leak(Box::new(5)) as *mut i32,
                                "int",
                                [("i", |__p| Box::new(__p))],
                            );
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
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut e: i32 = *__thrown;
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(e);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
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
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const env_3);
}
