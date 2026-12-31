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
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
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
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct epoll_data {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl epoll_data {
    pub fn ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
    pub fn fd(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn u32(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
    pub fn u64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct epoll_event {
    #[offset(0)]
    pub events: u32,
    #[offset(4)]
    #[byte_size(8)]
    pub data: epoll_data,
}
libcc2rs::shared_static!(
    pub static fds_0: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
pub fn write_later_1(mut arg: AnyPtr) -> AnyPtr {
    libcc2rs::c_usleep((20000_u32));
    libcc2rs::c_write(
        ({
            let __idx0 = (1) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
        ((arg).clone()),
        ((arg.reinterpret_cast::<i8>())
            .to_c_string_iterator()
            .count()),
    );
    return (AnyPtr::default());
}
pub fn with_writer_2(mut f: FnPtr<fn()>, mut text: Ptr<i8>) {
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    match nix::unistd::pipe() {
        Ok((__r, __w)) => {
            (fds_0.with(|v| v.decay())).write(FdRegistry::register(__r));
            elem!((fds_0.with(|v| v.decay())), 1).write(FdRegistry::register(__w));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(write_later_1)),
        ((text).to_any()),
    );
    ({ f.call() });
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    FdRegistry::close(
        ({
            let __idx0 = (0) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
    );
    FdRegistry::close(
        ({
            let __idx0 = (1) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
    );
}
pub fn use_read_3() {
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 16])));
    let mut n: isize = libcc2rs::c_read(
        ({
            let __idx0 = (0) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
        ((b.decay()).to_any()),
        (::std::mem::size_of::<[i8; 16]>()),
    );
    printf!(b"read %zd %s\n", n, b.decay());
}
pub fn use_poll_4() {
    let p: Value<libcc2rs::Pollfd> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Pollfd = Default::default();
            __record.fd = ({
                let __idx0 = (0) as usize;
                fds_0.with(|rc| rc.borrow()[__idx0])
            });
            __record.events = 1_i16;
            __record
        }),
    ));
    let mut n: i32 = libcc2rs::c_poll((p.as_pointer()), (1 as ::libc::nfds_t), (5000));
    printf!(
        b"poll %d %d\n",
        n,
        ((({ (*p.borrow()).revents } as i32) == 1) as i32)
    );
}
pub fn use_select_5() {
    let s: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
    (s.as_pointer()).with_mut(|__s| __s.zero());
    {
        let mut __tmp_0 = {
            ({
                let __idx0 = (0) as usize;
                fds_0.with(|rc| rc.borrow()[__idx0])
            })
        };
        (s.as_pointer()).with_mut(|__s| __s.set((__tmp_0)));
    };
    let t: Value<libcc2rs::Timeval> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Timeval = Default::default();
            __record.tv_sec = (5 as ::libc::time_t);
            __record
        }),
    ));
    let mut n: i32 = libcc2rs::c_select(
        (({
            let __idx0 = (0) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }) + 1),
        [
            (s.as_pointer()),
            (Ptr::<CFdSet>::null()),
            (Ptr::<CFdSet>::null()),
        ],
        (t.as_pointer()),
    );
    printf!(
        b"select %d %d\n",
        n,
        (({
            let mut __tmp_1 = {
                ({
                    let __idx0 = (0) as usize;
                    fds_0.with(|rc| rc.borrow()[__idx0])
                })
            };
            if (s.as_pointer()).with(|__s| __s.isset((__tmp_1))) {
                1
            } else {
                0
            }
        } != 0) as i32)
    );
}
pub fn use_epoll_6() {
    let mut e: i32 = libcc2rs::c_epoll_create1((0));
    let ev: Value<epoll_event> = Rc::new(RefCell::new(epoll_event {
        events: (1_u32),
        data: {
            let __u: Value<epoll_data> =
                Rc::new(RefCell::new(<epoll_data as ZeroInitialization>::zero_init()));
            epoll_data::fd(__u.as_pointer()).write(
                ({
                    let __idx0 = (0) as usize;
                    fds_0.with(|rc| rc.borrow()[__idx0])
                }),
            );
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
    }));
    let out: Value<epoll_event> = <Value<epoll_event>>::default();
    ({
        epoll_ctl_foreign(
            e,
            1,
            ({
                let __idx0 = (0) as usize;
                fds_0.with(|rc| rc.borrow()[__idx0])
            }),
            (ev.as_pointer()),
        )
    });
    let mut n: i32 = ({ epoll_wait_foreign(e, (out.as_pointer()), 1, 5000) });
    printf!(
        b"epoll %d %d\n",
        n,
        (((epoll_data::fd(field_ptr!(out.as_pointer(), data)).read())
            == ({
                let __idx0 = (0) as usize;
                fds_0.with(|rc| rc.borrow()[__idx0])
            })) as i32)
    );
    FdRegistry::close((e));
}
pub fn use_stream_7() {
    let mut f: Ptr<CFile> = Ptr::alloc(CFile::new(
        (libcc2rs::c_dup(
            ({
                let __idx0 = (0) as usize;
                fds_0.with(|rc| rc.borrow()[__idx0])
            }),
        )),
    ));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut s: Ptr<i8> = {
        let mut __tmp_2 = { b.decay() };
        if (::std::mem::size_of::<[i8; 16]>() as i32) <= 0 {
            Ptr::null()
        } else {
            let __max = ((::std::mem::size_of::<[i8; 16]>() as i32) - 1) as usize;
            let mut __dst = (__tmp_2).clone();
            let mut __count: usize = 0;
            let __prev_err = (f).with_mut(|__f| ::std::mem::take(&mut __f.err));
            while __count < __max {
                let __c = (f).getc();
                if __c < 0 {
                    break;
                }
                __dst.write(__c as i8);
                __dst += 1;
                __count += 1;
                if __c as u8 == b'\n' {
                    break;
                }
            }
            let __failed = (f).with_mut(|__f| {
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                ((__tmp_2).clone())
            }
        }
    };
    printf!(b"fgets %s", (s).clone());
    libcc2rs::c_fclose(((f).clone()));
}
pub fn use_readv_8() {
    let a: Value<Box<[i8]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    let v: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (a.decay()).to_any();
            __record.iov_len = 2_usize;
            __record
        }),
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (b.decay()).to_any();
            __record.iov_len = 7_usize;
            __record
        }),
    ])));
    let mut n: isize = libcc2rs::c_readv(
        ({
            let __idx0 = (0) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
        (v.decay()),
        (2),
    );
    printf!(b"readv %zd %.2s %s\n", n, a.decay(), b.decay());
}
libcc2rs::shared_static!(
    pub static port_9: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn client_10(mut arg: AnyPtr) -> AnyPtr {
    libcc2rs::c_usleep((20000_u32));
    let mut s: i32 = libcc2rs::c_socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    let a: Value<libcc2rs::SockaddrIn> = Rc::new(RefCell::new(Default::default()));
    (*a.borrow_mut()).sin_family = 2_u16;
    (*a.borrow_mut()).sin_port = (port_9.with(|rc| *rc.borrow()) as ::libc::in_port_t);
    (*a.borrow_mut()).sin_addr.s_addr =
        ((u32::to_be(((2130706433 as ::libc::in_addr_t) as u32))) as ::libc::in_addr_t);
    libcc2rs::c_connect(
        (s),
        ((a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
        (16usize as libc::socklen_t),
    );
    libcc2rs::c_usleep((20000_u32));
    libcc2rs::c_send(
        (s),
        ((Ptr::<i8>::from_string_literal(b"ping")).to_any()),
        (4_usize),
        (0),
    );
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    libcc2rs::c_recv(
        (s),
        ((b.decay()).to_any()),
        (::std::mem::size_of::<[i8; 8]>()),
        (0),
    );
    printf!(b"client %s\n", b.decay());
    FdRegistry::close((s));
    return (AnyPtr::default());
}
pub fn sockets_11() {
    let mut s: i32 = libcc2rs::c_socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    let a: Value<libcc2rs::SockaddrIn> = Rc::new(RefCell::new(Default::default()));
    (*a.borrow_mut()).sin_family = 2_u16;
    (*a.borrow_mut()).sin_addr.s_addr =
        ((u32::to_be(((2130706433 as ::libc::in_addr_t) as u32))) as ::libc::in_addr_t);
    libcc2rs::c_bind(
        (s),
        ((a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
        (16usize as libc::socklen_t),
    );
    libcc2rs::c_listen((s), (1));
    let n: Value<libc::socklen_t> = Rc::new(RefCell::new((16usize as libc::socklen_t)));
    libcc2rs::c_getsockname(
        (s),
        ((a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
        (n.as_pointer()),
    );
    port_9.with(|rc| *rc.borrow_mut() = ({ (*a.borrow()).sin_port } as i32));
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(client_10)),
        (AnyPtr::default()),
    );
    let mut c: i32 = libcc2rs::c_accept(
        (s),
        ((AnyPtr::default()).reinterpret_cast::<libcc2rs::Sockaddr>()),
        (Ptr::<libc::socklen_t>::null()),
    );
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    libcc2rs::c_recv(
        (c),
        ((b.decay()).to_any()),
        (::std::mem::size_of::<[i8; 8]>()),
        (0),
    );
    printf!(b"server %s\n", b.decay());
    libcc2rs::c_usleep((20000_u32));
    libcc2rs::c_send(
        (c),
        ((Ptr::<i8>::from_string_literal(b"pong")).to_any()),
        (4_usize),
        (0),
    );
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    FdRegistry::close((c));
    FdRegistry::close((s));
}
pub fn read_all_12(mut arg: AnyPtr) -> AnyPtr {
    let mut total: i64 = 0_i64;
    let mut n: isize = 0_isize;
    'loop_: while (({
        n = libcc2rs::c_read(
            ({
                let __idx0 = (0) as usize;
                fds_0.with(|rc| rc.borrow()[__idx0])
            }),
            ((b_13.with(|v| v.decay())).to_any()),
            (::std::mem::size_of::<[i8; 4096]>()),
        );
        n
    }) > 0_isize)
    {
        total += (n as i64);
    }
    arg.reinterpret_cast::<i64>().write(total);
    return (AnyPtr::default());
}
libcc2rs::shared_static!(
    static b_13: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4096).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
pub fn big_write_14() {
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    let total: Value<i64> = Rc::new(RefCell::new(0_i64));
    match nix::unistd::pipe() {
        Ok((__r, __w)) => {
            (fds_0.with(|v| v.decay())).write(FdRegistry::register(__r));
            elem!((fds_0.with(|v| v.decay())), 1).write(FdRegistry::register(__w));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(read_all_12)),
        ((total.as_pointer()).to_any()),
    );
    let mut big: Ptr<i8> = libcc2rs::c_calloc((1_usize), (1000000_usize)).reinterpret_cast::<i8>();
    let mut n: isize = libcc2rs::c_write(
        ({
            let __idx0 = (1) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
        ((big).to_any()),
        (1000000_usize),
    );
    FdRegistry::close(
        ({
            let __idx0 = (1) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
    );
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    printf!(b"write %zd %ld\n", n, (*total.borrow()));
    FdRegistry::close(
        ({
            let __idx0 = (0) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
    );
    libcc2rs::c_free(((big).to_any()));
}
pub fn tell_child_15(mut arg: AnyPtr) -> AnyPtr {
    libcc2rs::c_usleep((20000_u32));
    libcc2rs::c_write(
        (arg.reinterpret_cast::<i32>().read()),
        ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
        (1_usize),
    );
    return (AnyPtr::default());
}
pub fn wait_child_16() {
    match nix::unistd::pipe() {
        Ok((__r, __w)) => {
            (fds_0.with(|v| v.decay())).write(FdRegistry::register(__r));
            elem!((fds_0.with(|v| v.decay())), 1).write(FdRegistry::register(__w));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    let mut p: i32 = libcc2rs::c_fork();
    if (p == 0) {
        let c: Value<i8> = Rc::new(RefCell::new(0_i8));
        libcc2rs::c_read(
            ({
                let __idx0 = (0) as usize;
                fds_0.with(|rc| rc.borrow()[__idx0])
            }),
            ((c.as_pointer()).to_any()),
            (1_usize),
        );
        libcc2rs::cpp2rust_quick_exit((5));
    }
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(tell_child_15)),
        ((fds_0.with(|v| v.decay()).offset(1)).to_any()),
    );
    let status: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_waitpid((p), (status.as_pointer()), (0));
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    printf!(b"child %d\n", (((*status.borrow()) & 65280) >> 8));
    FdRegistry::close(
        ({
            let __idx0 = (0) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
    );
    FdRegistry::close(
        ({
            let __idx0 = (1) as usize;
            fds_0.with(|rc| rc.borrow()[__idx0])
        }),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    0;
    ({
        with_writer_2(
            FnPtr::<fn()>::new(use_read_3),
            Ptr::<i8>::from_string_literal(b"abc"),
        )
    });
    ({
        with_writer_2(
            FnPtr::<fn()>::new(use_poll_4),
            Ptr::<i8>::from_string_literal(b"abc"),
        )
    });
    ({
        with_writer_2(
            FnPtr::<fn()>::new(use_select_5),
            Ptr::<i8>::from_string_literal(b"abc"),
        )
    });
    ({
        with_writer_2(
            FnPtr::<fn()>::new(use_epoll_6),
            Ptr::<i8>::from_string_literal(b"abc"),
        )
    });
    ({
        with_writer_2(
            FnPtr::<fn()>::new(use_stream_7),
            Ptr::<i8>::from_string_literal(b"line\n"),
        )
    });
    ({
        with_writer_2(
            FnPtr::<fn()>::new(use_readv_8),
            Ptr::<i8>::from_string_literal(b"abcdef"),
        )
    });
    ({ sockets_11() });
    ({ big_write_14() });
    ({ wait_child_16() });
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(epoll_event);
libcc2rs::foreign_struct!(epoll_data);
::libcc2rs::foreign_function!(epoll_ctl_foreign = epoll_ctl(a0: i32 , a1: i32 , a2: i32 , a3: Ptr< epoll_event > , ) -> i32 );
::libcc2rs::foreign_function!(epoll_wait_foreign = epoll_wait(a0: i32 , a1: Ptr< epoll_event > , a2: i32 , a3: i32 , ) -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = fds_0.with(|_| ());
    let _ = port_9.with(|_| ());
}
