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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Ptr<i32> = libcc2rs::c_malloc(
        (((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as u64) as usize),
    )
    .reinterpret_cast::<i32>();
    let mut q: Ptr<i32> = libcc2rs::c_calloc(
        (3_usize as usize),
        ((::std::mem::size_of::<i32>() as u64) as usize),
    )
    .reinterpret_cast::<i32>();
    {
        {
            elem!(p, 0).write(1);
            elem!(p, 1).write(2)
        };
        elem!(p, 2).write(3)
    };
    {
        let mut __tmp_0 = { (q).to_any() };
        (__tmp_0).memcpy(
            &((p).to_any()),
            (((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as u64) as usize),
        );
        ((__tmp_0).clone())
    };
    printf!(
        b"%d %d %d\n",
        (elem!(q, 0).read()),
        (elem!(q, 1).read()),
        (elem!(q, 2).read())
    );
    libcc2rs::c_free(((p).to_any()));
    libcc2rs::c_free(((q).to_any()));
    let a: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::SockaddrUn = Default::default();
            __record.sun_family = 1_u16;
            __record.sun_path = i8::array_from_literal(b"/tmp/x\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
            __record
        }),
    ));
    let b: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::SockaddrUn = Default::default();
            __record.sun_path = Box::<[_]>::from([
                (('a' as i32) as i8),
                (('b' as i32) as i8),
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
                0_i8,
            ]);
            __record
        }),
    ));
    let in_: Value<libcc2rs::SockaddrIn> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::SockaddrIn = Default::default();
            __record.sin_zero = Box::<[_]>::from([1_u8, 2_u8, 3_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8]);
            __record
        }),
    ));
    printf!(
        b"%s %s %d %d\n",
        array_field_ptr!(a.as_pointer(), sun_path),
        array_field_ptr!(b.as_pointer(), sun_path),
        ((array_elem!(in_.as_pointer(), sin_zero, 2).read()) as i32),
        ((array_elem!(in_.as_pointer(), sin_zero, 3).read()) as i32)
    );
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
pub fn __cpp2rust_init_globals() {}
