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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub type O = i32;
pub const O_A: O = 0;
pub const O_B: O = 1;
pub unsafe fn operator_shl_0(os: LvalueRef<Stream>, mut o: O) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    return LvalueRef::bind(
        &mut (*{
            (*os).put_str(
                ::std::ffi::CStr::from_ptr(
                    ((*libcc2rs::LazyStatic::get(&raw mut n_1))[(o as i32) as usize])
                        as *const libc::c_char,
                )
                .to_bytes(),
            );
            &mut (*os)
        }),
    );
}
static mut n_1: libcc2rs::LazyStatic<[*const libc::c_char; 2]> =
    libcc2rs::LazyStatic::new(|| unsafe { [c"a".as_ptr(), c"b".as_ptr()] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut line: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"x;y".as_ptr()),
        (0..)
            .take_while(|&i| *(c"x;y".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_line = DestroyGuard::new(&raw mut line);
    {
        let mut c: usize = (line).find_chars(&[(';' as libc::c_char)], (0_usize));
        if ((c) != (usize::MAX)) {
            {
                (line).replace_chars((c), (usize::MAX), &[]);
            };
        }
    }
    let mut used: usize = 0_usize;
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (((({
            let _os: *mut Stream = &mut (*match (({
                {
                    let mut __tmp_2 = {
                        ({
                            temporary!(
                                __tmp_3 = std::slice::from_raw_parts(
                                    (c"0x1f".as_ptr()),
                                    (0..)
                                        .take_while(|&i| *(c"0x1f".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            );
                            stoi_2(LvalueRef::bind(&mut __tmp_3), (&mut used as *mut usize), 0)
                        })
                    };
                    (*libcc2rs::cout_unsafe()).put((__tmp_2));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((used as u64));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put_str(&string_bytes((&line)));
                    &mut (*__tmp_1)
                }
            });
            operator_shl_0(LvalueRef::bind(_os), O_B)
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(('\n' as libc::c_char));
            }
        }
    };
    let mut in_: Stream = {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_4 = std::slice::from_raw_parts(
                        (c"q 1".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"q 1".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut w: Vec<libc::c_char> = vec![0];
    let _dtor_w = DestroyGuard::new(&raw mut w);
    if (*{
        (in_).extract_string((&mut w));
        &mut (in_)
    })
    .is_failed()
    {
        return 1;
    }
    {
        let mut a: Vec<libc::c_char> = vec![0];
        let _dtor_a = DestroyGuard::new(&raw mut a);
        if !(*{
            (in_).extract_string((&mut a));
            &mut (in_)
        })
        .is_failed()
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&a)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            };
        }
    }
    let mut z: Vec<libc::c_char> = {
        let mut __s = ({
            let mut __s = vec![('\"' as libc::c_char)];
            __s.extend_from_slice((&w));
            __s
        });
        __s.append_chars(&[('\"' as libc::c_char)]);
        __s
    };
    let _dtor_z = DestroyGuard::new(&raw mut z);
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&z)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn stoi_2(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> i32 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: i64 = libc::strtol((begin), (&mut after as *mut *mut libc::c_char), (base));
    if (((after).cast_const()) == (begin)) {
        std::process::abort();
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        || ((value) != ((value as i32) as i64))
    {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return (value as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
