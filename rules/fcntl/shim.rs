// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, FdRegistry, MoveConstructible, Ptr, Record,
    Swappable, TriviallyCopyable, TriviallyDefaultConstructible, VaArg, VaArgGet,
    ZeroInitialization, c_status,
};
use nix::fcntl::{FcntlArg, FdFlag, OFlag};
use std::mem::{offset_of, size_of};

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
#[byte_size(size_of::<::libc::flock>())]
pub struct Flock {
    #[offset(offset_of!(::libc::flock, l_type))]
    pub l_type: i16,
    #[offset(offset_of!(::libc::flock, l_whence))]
    pub l_whence: i16,
    #[offset(offset_of!(::libc::flock, l_start))]
    pub l_start: i64,
    #[offset(offset_of!(::libc::flock, l_len))]
    pub l_len: i64,
    #[offset(offset_of!(::libc::flock, l_pid))]
    pub l_pid: i32,
}

impl Flock {
    fn to_c(&self) -> libc::flock {
        libc::flock {
            l_type: self.l_type,
            l_whence: self.l_whence,
            l_start: self.l_start,
            l_len: self.l_len,
            l_pid: self.l_pid,
        }
    }
}

pub fn c_dup_from(fd: i32, min: i32, close_on_exec: bool) -> i32 {
    let mut result = -1;
    c_status(FdRegistry::duplicate(fd, min, close_on_exec).map(|fd| result = fd));
    result
}

// Pointers to variadic functions take the further arguments in a box.
#[allow(clippy::boxed_local)]
pub fn c_fcntl(fd: i32, cmd: i32, va: Box<[VaArg]>) -> i32 {
    let int = || va.first().map_or(0, i32::get);
    let lock = || Ptr::<Flock>::get(&va[0]);
    let call = |arg: FcntlArg| {
        let mut result = -1;
        let call = || FdRegistry::with_fd(fd, |fd| nix::fcntl::fcntl(fd, arg));
        c_status(crate::without_turn(call).map(|r| result = r));
        result
    };
    match cmd {
        libc::F_DUPFD => c_dup_from(fd, int(), false),
        libc::F_DUPFD_CLOEXEC => c_dup_from(fd, int(), true),
        libc::F_GETFL => call(FcntlArg::F_GETFL),
        libc::F_SETFL => call(FcntlArg::F_SETFL(OFlag::from_bits_retain(int()))),
        libc::F_GETFD => call(FcntlArg::F_GETFD),
        libc::F_SETFD => call(FcntlArg::F_SETFD(FdFlag::from_bits_retain(int()))),
        libc::F_SETLK => call(FcntlArg::F_SETLK(&lock().with(Flock::to_c))),
        libc::F_SETLKW => call(FcntlArg::F_SETLKW(&lock().with(Flock::to_c))),
        libc::F_GETLK => {
            let lock = lock();
            let mut object = lock.with(Flock::to_c);
            let result = call(FcntlArg::F_GETLK(&mut object));
            if result >= 0 {
                lock.write(Flock {
                    l_type: object.l_type,
                    l_whence: object.l_whence,
                    l_start: object.l_start,
                    l_len: object.l_len,
                    l_pid: object.l_pid,
                });
            }
            result
        }
        _ => panic!("fcntl command {cmd} is not supported in the refcount model"),
    }
}
