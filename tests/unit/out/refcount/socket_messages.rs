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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct mmsghdr {
    #[offset(0)]
    #[byte_size(56)]
    pub msg_hdr: msghdr,
    #[offset(56)]
    pub msg_len: u32,
}
pub fn __cmsg_nxthdr_0(mut message: Ptr<msghdr>, mut cmsg: Ptr<cmsghdr>) -> Ptr<cmsghdr> {
    if (cmsg.with(|__s| __s.cmsg_len) < 16usize) {
        return Ptr::<cmsghdr>::null();
    }
    let mut end: Ptr<u8> = message
        .with(|__s| __s.msg_control.clone())
        .reinterpret_cast::<u8>()
        .offset((message.with(|__s| __s.msg_controllen)) as isize);
    let mut rest: usize = ((((end).clone() - cmsg.reinterpret_cast::<u8>()) as i64) as usize);
    let mut size: usize = ((((((cmsg.with(|__s| __s.cmsg_len)) as u64)
        .wrapping_add((::std::mem::size_of::<usize>() as u64)))
    .wrapping_sub(1_u64))
        & ((!((::std::mem::size_of::<usize>() as usize).wrapping_sub(1_usize)) as usize) as u64))
        as usize);
    if (rest < ((size as u64).wrapping_add((16usize as u64)) as usize)) {
        return Ptr::<cmsghdr>::null();
    }
    return (cmsg.reinterpret_cast::<u8>().offset((size) as isize)).reinterpret_cast::<cmsghdr>();
}
pub fn sendmsg_1(mut fd: i32, mut message: Ptr<msghdr>, mut flags: i32) -> isize {
    return libcc2rs::c_sendmsg(
        (fd),
        (
            (message.with(|__s| __s.msg_name.clone())),
            (message.with(|__s| __s.msg_namelen)),
        ),
        (
            (message.with(|__s| __s.msg_iov.clone())),
            (message.with(|__s| __s.msg_iovlen)),
        ),
        (
            (message.with(|__s| __s.msg_control.clone())),
            (message.with(|__s| __s.msg_controllen)),
        ),
        (flags),
    );
}
pub fn recvmsg_2(mut fd: i32, mut message: Ptr<msghdr>, flags: i32) -> isize {
    let flags: Value<i32> = Rc::new(RefCell::new(flags));
    let name_size: Value<libc::socklen_t> =
        Rc::new(RefCell::new(message.with(|__s| __s.msg_namelen)));
    let control_size: Value<usize> = Rc::new(RefCell::new(message.with(|__s| __s.msg_controllen)));
    let mut result: isize = libcc2rs::c_recvmsg(
        (fd),
        (
            (message.with(|__s| __s.msg_name.clone())),
            (name_size.as_pointer()),
        ),
        (
            (message.with(|__s| __s.msg_iov.clone())),
            (message.with(|__s| __s.msg_iovlen)),
        ),
        (
            (message.with(|__s| __s.msg_control.clone())),
            (control_size.as_pointer()),
        ),
        (flags.as_pointer()),
    );
    if (result >= 0_isize) {
        field!(message, msg_namelen).write({ (*name_size.borrow()) });
        field!(message, msg_controllen).write({ (*control_size.borrow()) });
        field!(message, msg_flags).write({ (*flags.borrow()) });
    }
    return result;
}
pub fn sendmmsg_3(mut fd: i32, mut messages: Ptr<mmsghdr>, mut count: u32, mut flags: i32) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < count) {
            'for_body: {
                let mut size: isize = ({
                    sendmsg_1(
                        fd,
                        (field_ptr!(messages.offset((i) as isize), msg_hdr)),
                        flags,
                    )
                });
                if (size < 0_isize) {
                    return if (i != 0) { (i as i32) } else { -1_i32 };
                }
                field!(elem!(messages, i), msg_len).write((size as u32));
            }
            i.prefix_inc();
        }
    }
    return (count as i32);
}
pub fn recvmmsg_4(
    mut fd: i32,
    mut messages: Ptr<mmsghdr>,
    mut count: u32,
    mut flags: i32,
    mut time: Ptr<libcc2rs::Timespec>,
) -> i32 {
    let mut first: i32 = (flags & !(65536_i32));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < count) {
            'for_body: {
                let mut size: isize = ({
                    recvmsg_2(
                        fd,
                        (field_ptr!(messages.offset((i) as isize), msg_hdr)),
                        if ((i != 0) && (first != flags)) {
                            (first | (64_i32))
                        } else {
                            first
                        },
                    )
                });
                if (size < 0_isize) {
                    return if (i != 0) { (i as i32) } else { -1_i32 };
                }
                field!(elem!(messages, i), msg_len).write((size as u32));
            }
            i.prefix_inc();
        }
    }
    return (count as i32);
}
pub fn send_fd_5(mut s: i32, fd: i32) {
    let fd: Value<i32> = Rc::new(RefCell::new(fd));
    let m: Value<msghdr> = Rc::new(RefCell::new(msghdr {
        msg_name: AnyPtr::default(),
        msg_namelen: 0 as libc::socklen_t,
        msg_iov: Ptr::<libcc2rs::Iovec>::null(),
        msg_iovlen: 0_usize,
        msg_control: AnyPtr::default(),
        msg_controllen: 0_usize,
        msg_flags: 0_i32,
    }));
    let c: Value<i8> = Rc::new(RefCell::new((('!' as i32) as i8)));
    let v: Value<libcc2rs::Iovec> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (c.as_pointer()).to_any();
            __record.iov_len = 1_usize;
            __record
        }),
    ));
    let u: Value<anon_6> = <Value<anon_6>>::default();
    {
        let mut __tmp_0 = { (u.as_pointer()).to_any() };
        (__tmp_0).memset((0) as u8, (24usize));
        ((__tmp_0).clone())
    };
    (*m.borrow_mut()).msg_iov = (v.as_pointer());
    (*m.borrow_mut()).msg_iovlen = 1_usize;
    (*m.borrow_mut()).msg_control = (anon_6::b(u.as_pointer())).to_any();
    (*m.borrow_mut()).msg_controllen = ::std::mem::size_of::<[i8; 24]>();
    let mut h: Ptr<cmsghdr> = (if ((m.as_pointer()).with(|__s| __s.msg_controllen) >= 16usize) {
        (m.as_pointer())
            .with(|__s| __s.msg_control.clone())
            .reinterpret_cast::<cmsghdr>()
    } else {
        Ptr::<cmsghdr>::null()
    });
    field!(h, cmsg_level).write(libc::SOL_SOCKET);
    field!(h, cmsg_type).write((1_i32));
    field!(h, cmsg_len).write(
        (((((((((16usize) as usize).wrapping_add((::std::mem::size_of::<usize>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as u64)
            & ((!((::std::mem::size_of::<usize>() as usize).wrapping_sub(1_usize)) as usize)
                as u64)) as u64)
            .wrapping_add(((::std::mem::size_of::<i32>()) as u64))) as usize),
    );
    {
        let mut __tmp_1 = {
            (((h).reinterpret_cast::<cmsghdr>().offset((1) as isize)).reinterpret_cast::<u8>())
                .to_any()
        };
        (__tmp_1).memcpy(
            &((fd.as_pointer()).to_any()),
            (::std::mem::size_of::<i32>()),
        );
        ((__tmp_1).clone())
    };
    let mut n: isize = ({ sendmsg_1(s, (m.as_pointer()), 0) });
    printf!(b"%zd\n", n);
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(24)]
pub struct anon_6 {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    __bytes: Box<[u8]>,
}
impl anon_6 {
    pub fn b(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn a(this: Ptr<Self>) -> Ptr<cmsghdr> {
        this.reinterpret_cast()
    }
}
pub fn receive_fd_7(mut s: i32) -> i32 {
    let m: Value<msghdr> = <Value<msghdr>>::default();
    {
        let mut __tmp_2 = { (m.as_pointer()).to_any() };
        (__tmp_2).memset((0) as u8, (56usize));
        ((__tmp_2).clone())
    };
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let v: Value<libcc2rs::Iovec> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (b.decay()).to_any();
            __record.iov_len = ::std::mem::size_of::<[i8; 8]>();
            __record
        }),
    ));
    let control: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..128).map(|_| 0_i8).collect::<Box<[i8]>>()));
    (*m.borrow_mut()).msg_iov = (v.as_pointer());
    (*m.borrow_mut()).msg_iovlen = 1_usize;
    (*m.borrow_mut()).msg_control = (control.decay()).to_any();
    (*m.borrow_mut()).msg_controllen = ::std::mem::size_of::<[i8; 128]>();
    let mut n: isize = ({ recvmsg_2(s, (m.as_pointer()), 0) });
    printf!(b"%zd %c %zu\n", n, ((*b.borrow())[(0) as usize] as i32), {
        (*m.borrow()).msg_controllen
    });
    let fd: Value<i32> = Rc::new(RefCell::new(-1_i32));
    {
        let mut h: Ptr<cmsghdr> = (if ((m.as_pointer()).with(|__s| __s.msg_controllen) >= 16usize) {
            (m.as_pointer())
                .with(|__s| __s.msg_control.clone())
                .reinterpret_cast::<cmsghdr>()
        } else {
            Ptr::<cmsghdr>::null()
        });
        'loop_: while !(h).is_null() {
            'for_body: {
                if ((h.with(|__s| __s.cmsg_level) == libc::SOL_SOCKET)
                    && (h.with(|__s| __s.cmsg_type) == (1_i32)))
                {
                    {
                        let mut __tmp_3 = { (fd.as_pointer()).to_any() };
                        (__tmp_3).memcpy(
                            &((((h).reinterpret_cast::<cmsghdr>().offset((1) as isize))
                                .reinterpret_cast::<u8>())
                            .to_any()),
                            (::std::mem::size_of::<i32>()),
                        );
                        ((__tmp_3).clone())
                    };
                }
            }
            h = ({ __cmsg_nxthdr_0((m.as_pointer()), (h).clone()) });
        }
    }
    return (*fd.borrow());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let p: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    libcc2rs::c_socketpair((1), (libc::SOCK_STREAM), (0), (s.decay()));
    {
        let mut __tmp_4 = { p.decay() };
        match nix::unistd::pipe() {
            Ok((__r, __w)) => {
                (__tmp_4).write(FdRegistry::register(__r));
                elem!((__tmp_4), 1).write(FdRegistry::register(__w));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    ({
        send_fd_5({ (*s.borrow())[(0) as usize] }, {
            (*p.borrow())[(1) as usize]
        })
    });
    let mut fd: i32 = ({ receive_fd_7({ (*s.borrow())[(1) as usize] }) });
    printf!(
        b"%d\n",
        (((fd != (*p.borrow())[(1) as usize]) && (fd >= 0)) as i32)
    );
    FdRegistry::close(({ (*p.borrow())[(1) as usize] }));
    libcc2rs::c_write(
        (fd),
        ((Ptr::<i8>::from_string_literal(b"sent")).to_any()),
        (4_usize),
    );
    FdRegistry::close((fd));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    libcc2rs::c_read(
        ({ (*p.borrow())[(0) as usize] }),
        ((b.decay()).to_any()),
        (8_usize),
    );
    printf!(b"%s\n", b.decay());
    FdRegistry::close(({ (*s.borrow())[(0) as usize] }));
    FdRegistry::close(({ (*s.borrow())[(1) as usize] }));
    let mut d: i32 = libcc2rs::c_socket((1), (libc::SOCK_DGRAM), (0));
    let mut e: i32 = libcc2rs::c_socket((1), (libc::SOCK_DGRAM), (0));
    let a: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::SockaddrUn = Default::default();
            __record.sun_family = 1_u16;
            __record.sun_path = i8::array_from_literal(b"/tmp/cpp2rust-msg-a\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
            __record
        }),
    ));
    let c: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::SockaddrUn = Default::default();
            __record.sun_family = 1_u16;
            __record.sun_path = i8::array_from_literal(b"/tmp/cpp2rust-msg-b\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
            __record
        }),
    ));
    let from: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(Default::default()));
    match (array_field_ptr!(a.as_pointer(), sun_path))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (array_field_ptr!(c.as_pointer(), sun_path))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    libcc2rs::c_bind(
        (d),
        ((a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
        (110usize as libc::socklen_t),
    );
    libcc2rs::c_bind(
        (e),
        ((c.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
        (110usize as libc::socklen_t),
    );
    let v: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"scat")).to_any();
            __record.iov_len = 4_usize;
            __record
        }),
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"ter")).to_any();
            __record.iov_len = 3_usize;
            __record
        }),
    ])));
    let m: Value<msghdr> = Rc::new(RefCell::new(msghdr {
        msg_name: AnyPtr::default(),
        msg_namelen: 0 as libc::socklen_t,
        msg_iov: Ptr::<libcc2rs::Iovec>::null(),
        msg_iovlen: 0_usize,
        msg_control: AnyPtr::default(),
        msg_controllen: 0_usize,
        msg_flags: 0_i32,
    }));
    (*m.borrow_mut()).msg_name = (c.as_pointer()).to_any();
    (*m.borrow_mut()).msg_namelen = (110usize as libc::socklen_t);
    (*m.borrow_mut()).msg_iov = v.decay();
    (*m.borrow_mut()).msg_iovlen = 2_usize;
    printf!(b"%zd\n", ({ sendmsg_1(d, (m.as_pointer()), 0,) }));
    let x: Value<Box<[i8]>> = Rc::new(RefCell::new((0..3).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let y: Value<Box<[i8]>> = Rc::new(RefCell::new((0..3).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let w: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (x.decay()).to_any();
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (y.decay()).to_any();
            __record.iov_len = 2_usize;
            __record
        }),
    ])));
    (*m.borrow_mut()).msg_name = (from.as_pointer()).to_any();
    (*m.borrow_mut()).msg_namelen = (110usize as libc::socklen_t);
    (*m.borrow_mut()).msg_iov = w.decay();
    let mut n: isize = ({ recvmsg_2(e, (m.as_pointer()), 0) });
    printf!(
        b"%zd %.3s %.2s %d %s\n",
        n,
        x.decay(),
        y.decay(),
        ((({ (*m.borrow()).msg_flags } & (32_i32)) != 0) as i32),
        array_field_ptr!(from.as_pointer(), sun_path)
    );
    let mm: Value<Box<[mmsghdr]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <mmsghdr>::default())
            .collect::<Box<[mmsghdr]>>(),
    ));
    {
        let mut __tmp_5 = { (mm.decay()).to_any() };
        (__tmp_5).memset((0) as u8, (128usize));
        ((__tmp_5).clone())
    };
    let o: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"one")).to_any();
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"four")).to_any();
            __record.iov_len = 4_usize;
            __record
        }),
    ])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*mm.borrow_mut())[(i) as usize].msg_hdr.msg_name = (c.as_pointer()).to_any();
                (*mm.borrow_mut())[(i) as usize].msg_hdr.msg_namelen =
                    (110usize as libc::socklen_t);
                (*mm.borrow_mut())[(i) as usize].msg_hdr.msg_iov = (o.decay().offset(i));
                (*mm.borrow_mut())[(i) as usize].msg_hdr.msg_iovlen = 1_usize;
            }
            i.prefix_inc();
        }
    }
    let mut r: i32 = ({ sendmmsg_3(d, mm.decay(), 2_u32, 0) });
    printf!(
        b"%d %u %u\n",
        r,
        { (*mm.borrow())[(0) as usize].msg_len },
        { (*mm.borrow())[(1) as usize].msg_len }
    );
    let q: Value<Box<[Box<[i8]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([0_i8; 8]),
        Box::<[_]>::from([0; 8]),
    ])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*mm.borrow_mut())[(i) as usize].msg_hdr.msg_name = (AnyPtr::default());
                (*mm.borrow_mut())[(i) as usize].msg_hdr.msg_namelen = (0 as libc::socklen_t);
                (*o.borrow_mut())[(i) as usize].iov_base = (q.decay().offset(i).decay()).to_any();
                (*o.borrow_mut())[(i) as usize].iov_len = 8_usize;
            }
            i.prefix_inc();
        }
    }
    r = ({ recvmmsg_4(e, mm.decay(), 2_u32, 0, Ptr::<libcc2rs::Timespec>::null()) });
    printf!(
        b"%d %u %u %s %s\n",
        r,
        { (*mm.borrow())[(0) as usize].msg_len },
        { (*mm.borrow())[(1) as usize].msg_len },
        q.decay().offset(0).decay(),
        q.decay().offset(1).decay()
    );
    (*m.borrow_mut()).msg_iov = w.decay();
    r = (({ recvmsg_2(e, (m.as_pointer()), (64_i32)) }) as i32);
    printf!(
        b"%d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EAGAIN) as i32)
    );
    FdRegistry::close((d));
    FdRegistry::close((e));
    match (array_field_ptr!(a.as_pointer(), sun_path))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (array_field_ptr!(c.as_pointer(), sun_path))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
pub fn __cpp2rust_init_globals() {}
