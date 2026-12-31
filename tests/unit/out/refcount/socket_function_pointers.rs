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
thread_local!(
    pub static do_bind_0: Value<FnPtr<fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32>> =
        Rc::new(RefCell::new(FnPtr::<
            fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32,
        >::new(bind_pointer_1)));
);
thread_local!(
    pub static do_connect_2: Value<
        FnPtr<fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32>,
    > = Rc::new(RefCell::new(FnPtr::<
        fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32,
    >::new(connect_pointer_3)));
);
thread_local!(
    pub static do_name_4: Value<
        FnPtr<fn(i32, Ptr<libcc2rs::Sockaddr>, Ptr<libc::socklen_t>) -> i32>,
    > = Rc::new(RefCell::new(FnPtr::<
        fn(i32, Ptr<libcc2rs::Sockaddr>, Ptr<libc::socklen_t>) -> i32,
    >::new(getsockname_pointer_5)));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (a.as_pointer()).to_any() };
        (__tmp_0).memset((0) as u8, (110usize));
        ((__tmp_0).clone())
    };
    (*a.borrow_mut()).sun_family = 1_u16;
    {
        let mut __tmp_1 = { array_field_ptr!(a.as_pointer(), sun_path) };
        let mut __s =
            (Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust-pointers.sock")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_1).write_c_bytes(&__s);
        ((__tmp_1).clone())
    };
    match (array_field_ptr!(a.as_pointer(), sun_path))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    let mut s: i32 = libcc2rs::c_socket((1), (libc::SOCK_STREAM), (0));
    printf!(
        b"%d\n",
        ({
            (*do_bind_0.with(Value::clone).borrow()).call(
                s,
                (a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
                (110usize as libc::socklen_t),
            )
        })
    );
    printf!(b"%d\n", libcc2rs::c_listen((s), (1)));
    let mut c: i32 = libcc2rs::c_socket((1), (libc::SOCK_STREAM), (0));
    printf!(
        b"%d\n",
        ({
            (*do_connect_2.with(Value::clone).borrow()).call(
                c,
                (a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
                (110usize as libc::socklen_t),
            )
        })
    );
    let b: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(Default::default()));
    let n: Value<libc::socklen_t> = Rc::new(RefCell::new((110usize as libc::socklen_t)));
    printf!(
        b"%d\n",
        ({
            (*do_name_4.with(Value::clone).borrow()).call(
                s,
                (b.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
                (n.as_pointer()),
            )
        })
    );
    printf!(b"%s\n", array_field_ptr!(b.as_pointer(), sun_path));
    FdRegistry::close((c));
    FdRegistry::close((s));
    match (array_field_ptr!(a.as_pointer(), sun_path))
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
pub fn bind_pointer_1(
    mut arg0: i32,
    mut arg1: Ptr<libcc2rs::Sockaddr>,
    mut arg2: libc::socklen_t,
) -> i32 {
    return libcc2rs::c_bind((arg0), ((arg1).clone()), (arg2));
}
pub fn connect_pointer_3(
    mut arg0: i32,
    mut arg1: Ptr<libcc2rs::Sockaddr>,
    mut arg2: libc::socklen_t,
) -> i32 {
    return libcc2rs::c_connect((arg0), ((arg1).clone()), (arg2));
}
pub fn getsockname_pointer_5(
    mut arg0: i32,
    mut arg1: Ptr<libcc2rs::Sockaddr>,
    mut arg2: Ptr<libc::socklen_t>,
) -> i32 {
    return libcc2rs::c_getsockname((arg0), ((arg1).clone()), ((arg2).clone()));
}
libcc2rs::foreign_struct!(cmsghdr);
pub fn __cpp2rust_init_globals() {
    let _ = do_bind_0.with(|_| ());
    let _ = do_connect_2.with(|_| ());
    let _ = do_name_4.with(|_| ());
}
