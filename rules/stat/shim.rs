// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, FdRegistry, Ptr, Record, Timespec, TriviallyCopyable, ZeroInitialization};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
// The fields have the sizes of those of libc::stat only in x86-64 Linux.
#[cfg_attr(
    all(target_os = "linux", target_arch = "x86_64"),
    derive(ByteRepr),
    byte_size(size_of::<::libc::stat>())
)]
pub struct Stat {
    #[offset(offset_of!(::libc::stat, st_dev))]
    pub st_dev: u64,
    #[offset(offset_of!(::libc::stat, st_ino))]
    pub st_ino: u64,
    #[offset(offset_of!(::libc::stat, st_nlink))]
    pub st_nlink: u64,
    #[offset(offset_of!(::libc::stat, st_mode))]
    pub st_mode: u32,
    #[offset(offset_of!(::libc::stat, st_uid))]
    pub st_uid: u32,
    #[offset(offset_of!(::libc::stat, st_gid))]
    pub st_gid: u32,
    #[offset(offset_of!(::libc::stat, st_rdev))]
    pub st_rdev: u64,
    #[offset(offset_of!(::libc::stat, st_size))]
    pub st_size: i64,
    #[offset(offset_of!(::libc::stat, st_blksize))]
    pub st_blksize: i64,
    #[offset(offset_of!(::libc::stat, st_blocks))]
    pub st_blocks: i64,
    #[offset(offset_of!(::libc::stat, st_atime))]
    pub st_atim: Timespec,
    #[offset(offset_of!(::libc::stat, st_mtime))]
    pub st_mtim: Timespec,
    #[offset(offset_of!(::libc::stat, st_ctime))]
    pub st_ctim: Timespec,
}

impl Stat {
    #[allow(clippy::unnecessary_cast)]
    pub fn from_libc(s: &::libc::stat) -> Self {
        Self {
            st_dev: s.st_dev as u64,
            st_ino: s.st_ino as u64,
            st_nlink: s.st_nlink as u64,
            st_mode: s.st_mode as u32,
            st_uid: s.st_uid,
            st_gid: s.st_gid,
            st_rdev: s.st_rdev as u64,
            st_size: s.st_size as i64,
            st_blksize: s.st_blksize as i64,
            st_blocks: s.st_blocks as i64,
            st_atim: Timespec {
                tv_sec: s.st_atime as i64,
                tv_nsec: s.st_atime_nsec as i64,
            },
            st_mtim: Timespec {
                tv_sec: s.st_mtime as i64,
                tv_nsec: s.st_mtime_nsec as i64,
            },
            st_ctim: Timespec {
                tv_sec: s.st_ctime as i64,
                tv_nsec: s.st_ctime_nsec as i64,
            },
        }
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
impl ByteRepr for Stat {
    fn byte_size() -> usize {
        size_of::<::libc::stat>()
    }
}

impl ByteRepr for ::libc::stat {}

crate::constructor::impl_trivial_copy_move!(::libc::stat,);

crate::constructor::impl_default_by_zeroed!(::libc::stat,);

// The result of a C function that returns -1 if it failed.
pub(crate) fn c_status<E: Into<std::io::Error>>(result: Result<(), E>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(error) => {
            let error: std::io::Error = error.into();
            crate::cpp2rust_errno().write(error.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    }
}

pub fn c_lstat(path: Ptr<i8>, stat: Ptr<Stat>) -> i32 {
    c_status(
        path.with_c_bytes(nix::sys::stat::lstat)
            .map(|s| stat.with_mut(|to| *to = Stat::from_libc(&s))),
    )
}

pub fn c_chmod(path: Ptr<i8>, mode: u32) -> i32 {
    use std::os::unix::fs::PermissionsExt;
    c_status(path.with_c_os_str(|path| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
    }))
}

pub fn c_fchmod(fd: i32, mode: u32) -> i32 {
    let mode = nix::sys::stat::Mode::from_bits_retain(mode as ::libc::mode_t);
    c_status(FdRegistry::with_fd(fd, |fd| {
        nix::sys::stat::fchmod(fd, mode)
    }))
}

pub fn c_mkfifo(path: Ptr<i8>, mode: u32) -> i32 {
    let mode = nix::sys::stat::Mode::from_bits_retain(mode as ::libc::mode_t);
    c_status(path.with_c_bytes(|path| nix::unistd::mkfifo(path, mode)))
}

// A null pointer sets both times to the current one.
pub fn c_utimensat(dir: i32, path: Ptr<i8>, times: Ptr<Timespec>, flags: i32) -> i32 {
    use nix::sys::stat::{UtimensatFlags, utimensat};
    use nix::sys::time::TimeSpec;
    let time = |i: usize| {
        if times.is_null() {
            TimeSpec::UTIME_NOW
        } else {
            times
                .offset(i)
                .with(|t| TimeSpec::new(t.tv_sec as _, t.tv_nsec as _))
        }
    };
    let (accessed, modified) = (time(0), time(1));
    let flags = if flags & ::libc::AT_SYMLINK_NOFOLLOW != 0 {
        UtimensatFlags::NoFollowSymlink
    } else {
        UtimensatFlags::FollowSymlink
    };
    c_status(path.with_c_bytes(|path| {
        if dir == ::libc::AT_FDCWD {
            utimensat(nix::fcntl::AT_FDCWD, path, &accessed, &modified, flags)
        } else {
            FdRegistry::with_fd(dir, |dir| utimensat(dir, path, &accessed, &modified, flags))
        }
    }))
}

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
#[byte_size(size_of::<::libc::statvfs>())]
pub struct Statvfs {
    #[offset(offset_of!(::libc::statvfs, f_bsize))]
    pub f_bsize: u64,
    #[offset(offset_of!(::libc::statvfs, f_frsize))]
    pub f_frsize: u64,
    #[offset(offset_of!(::libc::statvfs, f_blocks))]
    pub f_blocks: u64,
    #[offset(offset_of!(::libc::statvfs, f_bfree))]
    pub f_bfree: u64,
    #[offset(offset_of!(::libc::statvfs, f_bavail))]
    pub f_bavail: u64,
    #[offset(offset_of!(::libc::statvfs, f_files))]
    pub f_files: u64,
    #[offset(offset_of!(::libc::statvfs, f_ffree))]
    pub f_ffree: u64,
    #[offset(offset_of!(::libc::statvfs, f_favail))]
    pub f_favail: u64,
    #[offset(offset_of!(::libc::statvfs, f_fsid))]
    pub f_fsid: u64,
    #[offset(offset_of!(::libc::statvfs, f_flag))]
    pub f_flag: u64,
    #[offset(offset_of!(::libc::statvfs, f_namemax))]
    pub f_namemax: u64,
}

impl Statvfs {
    #[allow(clippy::unnecessary_cast)]
    fn from_nix(s: &nix::sys::statvfs::Statvfs) -> Self {
        Self {
            f_bsize: s.block_size() as u64,
            f_frsize: s.fragment_size() as u64,
            f_blocks: s.blocks() as u64,
            f_bfree: s.blocks_free() as u64,
            f_bavail: s.blocks_available() as u64,
            f_files: s.files() as u64,
            f_ffree: s.files_free() as u64,
            f_favail: s.files_available() as u64,
            f_fsid: s.filesystem_id() as u64,
            f_flag: s.flags().bits() as u64,
            f_namemax: s.name_max() as u64,
        }
    }
}

pub fn c_statvfs(path: Ptr<i8>, buffer: Ptr<Statvfs>) -> i32 {
    c_status(
        path.with_c_bytes(nix::sys::statvfs::statvfs)
            .map(|s| buffer.with_mut(|to| *to = Statvfs::from_nix(&s))),
    )
}

pub fn c_fstatvfs(fd: i32, buffer: Ptr<Statvfs>) -> i32 {
    c_status(
        FdRegistry::with_fd(fd, |fd| nix::sys::statvfs::fstatvfs(fd))
            .map(|s| buffer.with_mut(|to| *to = Statvfs::from_nix(&s))),
    )
}

impl ByteRepr for ::libc::statvfs {}

crate::constructor::impl_trivial_copy_move!(::libc::statvfs,);

crate::constructor::impl_default_by_zeroed!(::libc::statvfs,);

pub fn c_fstatat(directory: i32, path: Ptr<i8>, stat: Ptr<Stat>, flags: i32) -> i32 {
    let path = std::ffi::CString::new(path.to_c_u8_bytes()).expect("no zero is in a C string");
    let mut found: ::libc::stat = unsafe { std::mem::zeroed() };
    let status = crate::with_foreign_errno(|| {
        crate::with_directory(directory, |fd| unsafe {
            ::libc::fstatat(fd, path.as_ptr(), &mut found, flags)
        })
    });
    if status == 0 {
        stat.with_mut(|stat| *stat = Stat::from_libc(&found));
    }
    status
}
