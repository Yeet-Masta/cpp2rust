#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut names: [*const libc::c_char; 8] = [
        (c"::".as_ptr().cast_mut()).cast_const(),
        (c"::1".as_ptr().cast_mut()).cast_const(),
        (c"fe80::1".as_ptr().cast_mut()).cast_const(),
        (c"fec0::1".as_ptr().cast_mut()).cast_const(),
        (c"::ffff:1.2.3.4".as_ptr().cast_mut()).cast_const(),
        (c"::1.2.3.4".as_ptr().cast_mut()).cast_const(),
        (c"ff02::1".as_ptr().cast_mut()).cast_const(),
        (c"2001:db8::5".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (8) {
            'for_body: {
                let mut a: ::libc::in6_addr = std::mem::zeroed();
                {
                    unsafe extern "C" {
                        fn inet_pton(
                            af: i32,
                            src: *const libc::c_char,
                            dst: *mut ::libc::c_void,
                        ) -> i32;
                    }
                    inet_pton(
                        libc::AF_INET6,
                        names[(i) as usize],
                        (&mut a as *mut ::libc::in6_addr) as *mut ::libc::c_void,
                    )
                };
                libc::printf(
                    (c"%d%d%d%d%d%d%d%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    {
                        let mut __a: *const ::libc::in6_addr =
                            (&mut a as *mut ::libc::in6_addr) as *const ::libc::in6_addr;
                        ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(0) as usize])
                            == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(1) as usize])
                                == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(2) as usize])
                                == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(3) as usize])
                                == (0_u32))) as i32
                    },
                    {
                        let mut __a: *const ::libc::in6_addr =
                            (&mut a as *mut ::libc::in6_addr) as *const ::libc::in6_addr;
                        ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(0) as usize])
                            == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(1) as usize])
                                == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(2) as usize])
                                == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(3) as usize])
                                == (u32::to_be(1_u32)))) as i32
                    },
                    {
                        let mut __a: *const ::libc::in6_addr =
                            (&mut a as *mut ::libc::in6_addr) as *const ::libc::in6_addr;
                        ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(0) as usize])
                            & (u32::to_be(4290772992_u32)))
                            == (u32::to_be(4269801472_u32))) as i32
                    },
                    {
                        let mut __a: *const ::libc::in6_addr =
                            (&mut a as *mut ::libc::in6_addr) as *const ::libc::in6_addr;
                        ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(0) as usize])
                            & (u32::to_be(4290772992_u32)))
                            == (u32::to_be(4273995776_u32))) as i32
                    },
                    {
                        let mut __a: *const ::libc::in6_addr =
                            (&mut a as *mut ::libc::in6_addr) as *const ::libc::in6_addr;
                        ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(0) as usize])
                            == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(1) as usize])
                                == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(2) as usize])
                                == (u32::to_be(65535_u32)))) as i32
                    },
                    {
                        let mut __a: *const ::libc::in6_addr =
                            (&mut a as *mut ::libc::in6_addr) as *const ::libc::in6_addr;
                        ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(0) as usize])
                            == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(1) as usize])
                                == (0_u32))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(2) as usize])
                                == (0_u32))
                            && ((u32::from_be(
                                (*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                    .cast::<[u32; 4]>())[(3) as usize],
                            )) > (1_u32))) as i32
                    },
                    (((*((&mut a as *mut ::libc::in6_addr) as *const u8).offset((0) as isize))
                        as i32)
                        == (255)) as i32,
                    ((((*((&mut a as *mut ::libc::in6_addr) as *const u8).offset((0) as isize))
                        as i32)
                        == (255))
                        && ((((*((&mut a as *mut ::libc::in6_addr) as *const u8)
                            .offset((1) as isize)) as i32)
                            & (15))
                            == (2))) as i32,
                );
                libc::printf(
                    (c"%x %x %x %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (u16::from_be(
                        (*(&raw mut (*(&mut a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u16; 8]>())[(0) as usize],
                    )) as i32,
                    u32::from_be(
                        (*(&raw mut (*(&mut a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(3) as usize],
                    ),
                    ((*(&mut a as *mut ::libc::in6_addr)).s6_addr)[(15) as usize] as i32,
                    {
                        let mut __a: *const ::libc::in6_addr =
                            (&mut a as *mut ::libc::in6_addr) as *const ::libc::in6_addr;
                        let mut __b: *const ::libc::in6_addr =
                            &(*libcc2rs::in6addr_loopback_unsafe()) as *const ::libc::in6_addr;
                        ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                            .cast::<[u32; 4]>())[(0) as usize])
                            == ((*(&raw mut (*(__b as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(0) as usize]))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(1) as usize])
                                == ((*(&raw mut (*(__b as *mut ::libc::in6_addr)).s6_addr)
                                    .cast::<[u32; 4]>())[(1) as usize]))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(2) as usize])
                                == ((*(&raw mut (*(__b as *mut ::libc::in6_addr)).s6_addr)
                                    .cast::<[u32; 4]>())[(2) as usize]))
                            && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr)
                                .cast::<[u32; 4]>())[(3) as usize])
                                == ((*(&raw mut (*(__b as *mut ::libc::in6_addr)).s6_addr)
                                    .cast::<[u32; 4]>())[(3) as usize])))
                            as i32
                    },
                );
            }
            i.prefix_inc();
        }
    }
    let mut a: ::libc::in6_addr =
        libcc2rs::unsafe_in6addr_of([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    let mut b: ::libc::in6_addr = *libcc2rs::in6addr_any_unsafe();
    (*(&raw mut (*(&mut a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())[(0) as usize] =
        u32::to_be(536939960_u32);
    (*(&raw mut (*(&mut a as *mut ::libc::in6_addr)).s6_addr).cast::<[u16; 8]>())[(2) as usize] =
        u16::to_be(7_u16);
    let mut text: [libc::c_char; 46] = [0 as libc::c_char; 46];
    libc::puts({
        unsafe extern "C" {
            fn inet_ntop(
                af: i32,
                src: *const ::libc::c_void,
                dst: *mut libc::c_char,
                size: u32,
            ) -> *const libc::c_char;
        }
        inet_ntop(
            libc::AF_INET6,
            (&mut a as *mut ::libc::in6_addr) as *const ::libc::c_void,
            text.as_mut_ptr(),
            ::std::mem::size_of::<[libc::c_char; 46]>() as libc::socklen_t,
        )
    });
    libc::puts({
        unsafe extern "C" {
            fn inet_ntop(
                af: i32,
                src: *const ::libc::c_void,
                dst: *mut libc::c_char,
                size: u32,
            ) -> *const libc::c_char;
        }
        inet_ntop(
            libc::AF_INET6,
            (&mut b as *mut ::libc::in6_addr) as *const ::libc::c_void,
            text.as_mut_ptr(),
            ::std::mem::size_of::<[libc::c_char; 46]>() as libc::socklen_t,
        )
    });
    let mut s: ::libc::sockaddr_in6 = std::mem::zeroed();
    s.sin6_addr = *libcc2rs::in6addr_any_unsafe();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        {
            let sa = core::slice::from_raw_parts(
                ((&mut s.sin6_addr as *mut ::libc::in6_addr) as *const ::libc::c_void) as *const u8,
                16_usize,
            );
            let sb = core::slice::from_raw_parts(
                ((&(*libcc2rs::in6addr_any_unsafe()) as *const ::libc::in6_addr)
                    as *const ::libc::c_void) as *const u8,
                16_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        },
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
