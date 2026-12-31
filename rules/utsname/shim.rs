// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, MoveConstructible, Ptr, Record, Swappable,
    TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
};
use std::mem::{offset_of, size_of};
use std::os::unix::ffi::OsStrExt;

const LEN: usize = size_of::<::libc::utsname>() / 6;

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::utsname>())]
pub struct Utsname {
    #[offset(offset_of!(::libc::utsname, sysname))]
    #[byte_size(LEN)]
    #[array_len(LEN)]
    pub sysname: Box<[i8]>,
    #[offset(offset_of!(::libc::utsname, nodename))]
    #[byte_size(LEN)]
    #[array_len(LEN)]
    pub nodename: Box<[i8]>,
    #[offset(offset_of!(::libc::utsname, release))]
    #[byte_size(LEN)]
    #[array_len(LEN)]
    pub release: Box<[i8]>,
    #[offset(offset_of!(::libc::utsname, version))]
    #[byte_size(LEN)]
    #[array_len(LEN)]
    pub version: Box<[i8]>,
    #[offset(offset_of!(::libc::utsname, machine))]
    #[byte_size(LEN)]
    #[array_len(LEN)]
    pub machine: Box<[i8]>,
    #[offset(offset_of!(::libc::utsname, domainname))]
    #[byte_size(LEN)]
    #[array_len(LEN)]
    pub domainname: Box<[i8]>,
}

impl ByteRepr for ::libc::utsname {}

crate::constructor::impl_trivial_copy_move!(::libc::utsname,);

crate::constructor::impl_default_by_zeroed!(::libc::utsname,);

pub fn c_uname(name: Ptr<Utsname>) -> i32 {
    let system = match nix::sys::utsname::uname() {
        Ok(system) => system,
        Err(error) => {
            crate::cpp2rust_errno().write(error as i32);
            return -1;
        }
    };
    let field = |text: &std::ffi::OsStr| -> Box<[i8]> {
        let mut bytes = vec![0; LEN];
        for (to, from) in bytes.iter_mut().zip(text.as_bytes()) {
            *to = *from as i8;
        }
        bytes.into()
    };
    name.write(Utsname {
        sysname: field(system.sysname()),
        nodename: field(system.nodename()),
        release: field(system.release()),
        version: field(system.version()),
        machine: field(system.machine()),
        domainname: field(system.domainname()),
    });
    0
}
