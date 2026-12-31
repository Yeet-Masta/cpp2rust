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
pub fn check_from_0(
    mut receiver: i32,
    mut sender: i32,
    mut expected: Ptr<libcc2rs::SockaddrStorage>,
    mut expected_len: libc::socklen_t,
) {
    let sent: Value<i8> = Rc::new(RefCell::new((('x' as i32) as i8)));
    let received: Value<i8> = Rc::new(RefCell::new(0_i8));
    assert!(
        (libcc2rs::c_send((sender), ((sent.as_pointer()).to_any()), (1_usize), (0)) == 1_isize)
    );
    let from: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (from.as_pointer()).to_any() };
        (__tmp_0).memset((165) as u8, (128usize));
        ((__tmp_0).clone())
    };
    let len: Value<libc::socklen_t> = Rc::new(RefCell::new((128usize as libc::socklen_t)));
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            ((from.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 1_isize)
    );
    assert!(({ ((*len.borrow()) == expected_len) }));
    assert!(({ (((*received.borrow()) as i32) == ((*sent.borrow()) as i32)) }));
    assert!(
        (((from.as_pointer()).to_any())
            .memcmp(&((expected).to_any()), ({ ((*len.borrow()) as usize) }))
            == 0)
    );
    {
        let mut i: u32 = ((*len.borrow()) as u32);
        'loop_: while ((i as usize) < 128usize) {
            'for_body: {
                assert!(
                    (((elem!(((from.as_pointer()).reinterpret_cast::<u8>()), i).read()) as i32)
                        == 165)
                );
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
    let mut receiver: i32 = libcc2rs::c_socket((1), (libc::SOCK_DGRAM), (0));
    let mut sender: i32 = libcc2rs::c_socket((1), (libc::SOCK_DGRAM), (0));
    assert!((receiver >= 0));
    assert!((sender >= 0));
    let addr: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    let len: Value<libc::socklen_t> = Rc::new(RefCell::new((128usize as libc::socklen_t)));
    assert!(
        (libcc2rs::c_getsockname(
            (receiver),
            ((addr.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    let mut un: Ptr<libcc2rs::SockaddrUn> =
        (addr.as_pointer()).reinterpret_cast::<libcc2rs::SockaddrUn>();
    {
        let mut __tmp_1 = { (array_field_ptr!(un, sun_path)).to_any() };
        (__tmp_1).memcpy(
            &((Ptr::<i8>::from_string_literal(b"recvfrom-receiver")).to_any()),
            (::std::mem::size_of::<[i8; 18]>()),
        );
        ((__tmp_1).clone())
    };
    (*len.borrow_mut()) = ((((2_usize as usize).wrapping_add(
        (array_field_ptr!(un, sun_path))
            .to_c_string_iterator()
            .count(),
    ))
    .wrapping_add(1_usize)) as libc::socklen_t);
    assert!(
        (libcc2rs::c_bind(
            (receiver),
            ((addr.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            ({ (*len.borrow()) })
        ) == 0)
    );
    assert!(
        (libcc2rs::c_connect(
            (sender),
            ((addr.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            ({ (*len.borrow()) })
        ) == 0)
    );
    let received: Value<i8> = Rc::new(RefCell::new(0_i8));
    assert!(
        (libcc2rs::c_send(
            (sender),
            ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
            (1_usize),
            (0)
        ) == 1_isize)
    );
    let from: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    let from_len: Value<libc::socklen_t> = Rc::new(RefCell::new((128usize as libc::socklen_t)));
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            ((from.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (from_len.as_pointer())
        ) == 1_isize)
    );
    assert!(({ (((*received.borrow()) as i32) == ('x' as i32)) }));
    assert!(
        (libcc2rs::c_send(
            (sender),
            ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
            (1_usize),
            (0)
        ) == 1_isize)
    );
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            (Ptr::<libcc2rs::Sockaddr>::null()),
            (Ptr::<libc::socklen_t>::null())
        ) == 1_isize)
    );
    assert!(({ (((*received.borrow()) as i32) == ('x' as i32)) }));
    (*received.borrow_mut()) = 0_i8;
    (*len.borrow_mut()) = (77 as libc::socklen_t);
    assert!(
        (libcc2rs::c_send(
            (sender),
            ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
            (1_usize),
            (0)
        ) == 1_isize)
    );
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            (Ptr::<libcc2rs::Sockaddr>::null()),
            (len.as_pointer())
        ) == 1_isize)
    );
    assert!(({ ((*len.borrow()) == (77 as libc::socklen_t)) }));
    assert!(({ (((*received.borrow()) as i32) == ('x' as i32)) }));
    {
        let mut __tmp_2 = { (array_field_ptr!(un, sun_path)).to_any() };
        (__tmp_2).memcpy(
            &((Ptr::<i8>::from_string_literal(b"recvfrom-sender")).to_any()),
            (::std::mem::size_of::<[i8; 16]>()),
        );
        ((__tmp_2).clone())
    };
    (*len.borrow_mut()) = ((((2_usize as usize).wrapping_add(
        (array_field_ptr!(un, sun_path))
            .to_c_string_iterator()
            .count(),
    ))
    .wrapping_add(1_usize)) as libc::socklen_t);
    assert!(
        (libcc2rs::c_bind(
            (sender),
            ((addr.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            ({ (*len.borrow()) })
        ) == 0)
    );
    (*len.borrow_mut()) = (128usize as libc::socklen_t);
    assert!(
        (libcc2rs::c_getsockname(
            (sender),
            ((addr.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    ({ check_from_0(receiver, sender, (addr.as_pointer()), { (*len.borrow()) }) });
    (*received.borrow_mut()) = 0_i8;
    assert!(
        (libcc2rs::c_send(
            (sender),
            ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
            (1_usize),
            (0)
        ) == 1_isize)
    );
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            (Ptr::<libcc2rs::Sockaddr>::null()),
            (Ptr::<libc::socklen_t>::null())
        ) == 1_isize)
    );
    assert!(({ (((*received.borrow()) as i32) == ('x' as i32)) }));
    (*received.borrow_mut()) = 0_i8;
    (*len.borrow_mut()) = (77 as libc::socklen_t);
    assert!(
        (libcc2rs::c_send(
            (sender),
            ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
            (1_usize),
            (0)
        ) == 1_isize)
    );
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            (Ptr::<libcc2rs::Sockaddr>::null()),
            (len.as_pointer())
        ) == 1_isize)
    );
    assert!(({ ((*len.borrow()) == (77 as libc::socklen_t)) }));
    assert!(({ (((*received.borrow()) as i32) == ('x' as i32)) }));
    assert!((FdRegistry::close((sender)) == 0));
    assert!((FdRegistry::close((receiver)) == 0));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"recvfrom-sender"))
            .with_c_bytes(|__path| nix::unistd::unlink(__path))
        {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"recvfrom-receiver"))
            .with_c_bytes(|__path| nix::unistd::unlink(__path))
        {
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
