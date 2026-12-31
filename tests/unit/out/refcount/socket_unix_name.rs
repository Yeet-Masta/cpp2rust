extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct msghdr {
    #[offset(0)]
    #[byte_size(8)]
    pub msg_name: AnyPtr,
    #[offset(8)]
    pub msg_namelen: libc::socklen_t,
    #[offset(16)]
    #[byte_size(8)]
    pub msg_iov: Ptr<libcc2rs::Iovec>,
    #[offset(24)]
    pub msg_iovlen: usize,
    #[offset(32)]
    #[byte_size(8)]
    pub msg_control: AnyPtr,
    #[offset(40)]
    pub msg_controllen: usize,
    #[offset(48)]
    pub msg_flags: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cmsghdr {
    #[offset(0)]
    pub cmsg_len: usize,
    #[offset(8)]
    pub cmsg_level: i32,
    #[offset(12)]
    pub cmsg_type: i32,
    #[offset(16)]
    #[byte_size(0)]
    #[array_len(0)]
    pub __cmsg_data: Box<[u8]>,
}
pub fn check_name_0(mut fd: i32, mut path: Ptr<i8>) {
    let full: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (full.as_pointer()).to_any() };
        (__tmp_0).memset((165) as u8, (128usize));
        ((__tmp_0).clone())
    };
    let actual: Value<libc::socklen_t> = Rc::new(RefCell::new((128usize as libc::socklen_t)));
    assert!(
        (libcc2rs::c_getsockname(
            (fd),
            ((full.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (actual.as_pointer())
        ) == 0)
    );
    assert!((({ (*full.borrow()).ss_family } as i32) == 1));
    assert!(({ (((*actual.borrow()) as usize) >= 2_usize) }));
    assert!(({ (((*actual.borrow()) as usize) < 128usize) }));
    if !(path).is_null() {
        let mut path_len: libc::socklen_t = (((2_usize as usize)
            .wrapping_add((path).to_c_string_iterator().count()))
            as libc::socklen_t);
        assert!(
            ({
                (((*actual.borrow()) == path_len)
                    || ((*actual.borrow()) == (path_len).wrapping_add((1 as libc::socklen_t))))
            })
        );
        assert!(
            (((array_field_ptr!(
                ((full.as_pointer()).reinterpret_cast::<libcc2rs::SockaddrUn>()),
                sun_path
            ))
            .to_any())
            .memcmp(&((path).to_any()), ((path).to_c_string_iterator().count()))
                == 0)
        );
    } else {
        assert!(
            ({
                ((((*actual.borrow()) as usize) == 2_usize)
                    || (((*actual.borrow()) as usize) == 16usize))
            })
        );
    }
    printf!(
        b"%s: length %u\n",
        if !(path).is_null() {
            Ptr::<i8>::from_string_literal(b"named")
        } else {
            Ptr::<i8>::from_string_literal(b"unnamed")
        },
        ((*actual.borrow()) as u32)
    );
    let mut capacities: [libc::socklen_t; 6] = [
        (0 as libc::socklen_t),
        (1 as libc::socklen_t),
        (2 as libc::socklen_t),
        (*actual.borrow()).wrapping_sub((1 as libc::socklen_t)),
        (*actual.borrow()),
        (*actual.borrow()).wrapping_add((1 as libc::socklen_t)),
    ];
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (::std::mem::size_of::<[libc::socklen_t; 6]>() as usize)
                .wrapping_div((::std::mem::size_of::<libc::socklen_t>() as usize)))
        {
            'for_body: {
                let out: Value<Box<[u8]>> =
                    Rc::new(RefCell::new((0..136).map(|_| 0_u8).collect::<Box<[u8]>>()));
                {
                    let mut __tmp_1 = { (out.decay()).to_any() };
                    (__tmp_1).memset((165) as u8, (::std::mem::size_of::<[u8; 136]>()));
                    ((__tmp_1).clone())
                };
                let len: Value<libc::socklen_t> = Rc::new(RefCell::new(capacities[(i) as usize]));
                assert!(
                    (libcc2rs::c_getsockname(
                        (fd),
                        (out.decay().reinterpret_cast::<libcc2rs::Sockaddr>()),
                        (len.as_pointer())
                    ) == 0)
                );
                assert!(({ ((*len.borrow()) == (*actual.borrow())) }));
                let mut copied: u32 = (if (capacities[(i) as usize] < (*actual.borrow())) {
                    capacities[(i) as usize]
                } else {
                    (*actual.borrow())
                } as u32);
                assert!(
                    (((out.decay()).to_any())
                        .memcmp(&((full.as_pointer()).to_any()), (copied as usize))
                        == 0)
                );
                {
                    let mut j: u32 = copied;
                    'loop_: while ((j as usize) < ::std::mem::size_of::<[u8; 136]>()) {
                        'for_body: {
                            assert!(({ (((*out.borrow())[(j) as usize] as i32) == 165) }));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut fd: i32 = libcc2rs::c_socket((1), (libc::SOCK_DGRAM), (0));
    assert!((fd >= 0));
    ({ check_name_0(fd, Ptr::<i8>::null()) });
    let addr: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_2 = { (addr.as_pointer()).to_any() };
        (__tmp_2).memset((0) as u8, (128usize));
        ((__tmp_2).clone())
    };
    let len: Value<libc::socklen_t> = Rc::new(RefCell::new((128usize as libc::socklen_t)));
    assert!(
        (libcc2rs::c_getsockname(
            (fd),
            ((addr.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    let mut un: Ptr<libcc2rs::SockaddrUn> =
        (addr.as_pointer()).reinterpret_cast::<libcc2rs::SockaddrUn>();
    {
        let mut __tmp_3 = { (array_field_ptr!(un, sun_path)).to_any() };
        (__tmp_3).memcpy(
            &((Ptr::<i8>::from_string_literal(b"socket-unix-name")).to_any()),
            (::std::mem::size_of::<[i8; 17]>()),
        );
        ((__tmp_3).clone())
    };
    assert!(
        (libcc2rs::c_bind(
            (fd),
            ((addr.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (((2_usize as usize).wrapping_add(
                (array_field_ptr!(un, sun_path))
                    .to_c_string_iterator()
                    .count()
            )) as libc::socklen_t)
        ) == 0)
    );
    ({ check_name_0(fd, array_field_ptr!(un, sun_path)) });
    assert!((FdRegistry::close((fd)) == 0));
    assert!(
        (match (array_field_ptr!(un, sun_path)).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
pub fn __cpp2rust_init_globals() {}
