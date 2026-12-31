// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{AnyPtr, FdRegistry, Ptr, c_status, with_foreign_errno};
use std::ffi::c_char;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::{OsStrExt, OsStringExt};

pub fn c_link(from: Ptr<i8>, to: Ptr<i8>) -> i32 {
    c_status(from.with_c_os_str(|from| to.with_c_os_str(|to| std::fs::hard_link(from, to))))
}

pub fn c_symlink(target: Ptr<i8>, path: Ptr<i8>) -> i32 {
    c_status(target.with_c_os_str(|target| {
        path.with_c_os_str(|path| std::os::unix::fs::symlink(target, path))
    }))
}

// The target isn't terminated, and is cut to the size of the buffer.
pub fn c_readlink(path: Ptr<i8>, buffer: Ptr<i8>, size: usize) -> isize {
    let mut length = 0;
    let status = c_status(
        path.with_c_os_str(|path| std::fs::read_link(path))
            .map(|target| {
                let target = target.as_os_str().as_bytes();
                length = target.len().min(size);
                buffer.write_c_bytes(&target[..length]);
            }),
    );
    if status == 0 { length as isize } else { -1 }
}

pub fn c_truncate(path: Ptr<i8>, length: i64) -> i32 {
    c_status(path.with_c_bytes(|path| nix::unistd::truncate(path, length)))
}

// Allocates the result if there is no buffer.
pub fn c_getcwd(buffer: Ptr<i8>, size: usize) -> Ptr<i8> {
    let mut result = Ptr::null();
    c_status(std::env::current_dir().and_then(|path| {
        let mut path = path.into_os_string().into_vec();
        if buffer.is_null() {
            result = Ptr::alloc_c_str(&path);
            return Ok(());
        }
        if size == 0 || path.len() >= size {
            let error = if size == 0 {
                libc::EINVAL
            } else {
                libc::ERANGE
            };
            return Err(std::io::Error::from_raw_os_error(error));
        }
        path.push(0);
        buffer.write_c_bytes(&path);
        result = buffer.clone();
        Ok(())
    }));
    result
}

pub fn c_chdir(path: Ptr<i8>) -> i32 {
    c_status(path.with_c_os_str(|path| std::env::set_current_dir(path)))
}

pub fn c_access(path: Ptr<i8>, mode: i32) -> i32 {
    let mode = nix::unistd::AccessFlags::from_bits_retain(mode);
    c_status(path.with_c_bytes(|path| nix::unistd::access(path, mode)))
}

pub fn c_dup(fd: i32) -> i32 {
    crate::c_dup_from(fd, 0, false)
}

pub fn c_dup2(old: i32, new: i32) -> i32 {
    if new < 0 {
        crate::cpp2rust_errno().write(libc::EBADF);
        return -1;
    }
    match c_status(FdRegistry::replace(old, new)) {
        0 => new,
        error => error,
    }
}

pub fn c_fsync(fd: i32) -> i32 {
    c_status(FdRegistry::with_fd(fd, |fd| nix::unistd::fsync(fd)))
}

pub fn c_getgroups(count: i32, groups: Ptr<u32>) -> i32 {
    let mut found = vec![0; usize::try_from(count).unwrap_or(0)];
    let result = with_foreign_errno(|| unsafe { libc::getgroups(count, found.as_mut_ptr()) });
    if count > 0 {
        for (i, group) in found.iter().take(result.max(0) as usize).enumerate() {
            groups.offset(i).write(*group);
        }
    }
    result
}

// The string that a function of C writes to a buffer.
fn string_from(fill: impl FnOnce(*mut c_char, usize) -> i32) -> Ptr<i8> {
    let mut buffer = vec![0_u8; 256];
    match fill(buffer.as_mut_ptr().cast(), buffer.len() - 1) {
        0 => {
            buffer.truncate(buffer.iter().position(|&c| c == 0).unwrap());
            Ptr::alloc_c_str(&buffer)
        }
        error => {
            crate::cpp2rust_errno().write(error);
            Ptr::null()
        }
    }
}

pub fn c_getlogin() -> Ptr<i8> {
    string_from(|buffer, size| unsafe { unsafe_unistd::getlogin_r(buffer, size) })
}

pub fn c_ttyname(fd: i32) -> Ptr<i8> {
    string_from(|buffer, size| {
        FdRegistry::with_fd(fd, |fd| unsafe {
            libc::ttyname_r(fd.as_raw_fd(), buffer, size)
        })
    })
}

pub fn c_ctermid(buffer: Ptr<i8>) -> Ptr<i8> {
    if buffer.is_null() {
        return Ptr::alloc_c_str(b"/dev/tty");
    }
    buffer.write_c_bytes(b"/dev/tty\0");
    buffer
}

pub fn c_confstr(name: i32, buffer: Ptr<i8>, size: usize) -> usize {
    let mut value = vec![0_u8; size];
    let place = if size == 0 {
        std::ptr::null_mut()
    } else {
        value.as_mut_ptr().cast()
    };
    let needed = with_foreign_errno(|| unsafe { libc::confstr(name, place, size) });
    if needed > 0 && size > 0 {
        value.truncate(needed.min(size));
        buffer.write_c_bytes(&value);
    }
    needed
}

pub fn c_getentropy(buffer: AnyPtr, size: usize) -> i32 {
    buffer.reinterpret_cast::<u8>().with_slice_mut(size, |to| {
        with_foreign_errno(|| unsafe { libc::getentropy(to.as_mut_ptr().cast(), size) })
    })
}

#[cfg(target_os = "linux")]
pub fn c_getrandom(buffer: AnyPtr, size: usize, flags: u32) -> isize {
    buffer.reinterpret_cast::<u8>().with_slice_mut(size, |to| {
        with_foreign_errno(|| unsafe { libc::getrandom(to.as_mut_ptr().cast(), size, flags) })
    })
}

/// The functions of the unsafe model that the libc crate doesn't have.
pub mod unsafe_unistd {
    use libc::c_char;

    unsafe extern "C" {
        pub fn getlogin_r(buffer: *mut c_char, size: usize) -> i32;
        pub fn ctermid(buffer: *mut c_char) -> *mut c_char;
        #[cfg(target_os = "linux")]
        pub fn get_current_dir_name() -> *mut c_char;
    }
}

pub fn c_usleep(time: u32) -> i32 {
    crate::without_foreign_turn(|| unsafe { libc::usleep(time) })
}

#[derive(Default)]
struct Environment {
    // The strings that the array is made of.
    strings: Vec<Vec<u8>>,
    array: Ptr<Ptr<i8>>,
    environ: crate::Value<Ptr<Ptr<i8>>>,
}

crate::thread::runtime_static! {
    static ENVIRONMENT: std::cell::RefCell<Environment> = std::cell::RefCell::default();
}

/// The address of environ, which is an array of copies of the variables. There
/// is a new one if the variables changed, unless the program set environ.
pub fn c_environ() -> Ptr<Ptr<Ptr<i8>>> {
    use std::os::unix::ffi::OsStrExt;
    let variables = std::env::vars_os();
    let strings = variables.map(|(name, value)| [name.as_bytes(), b"=", value.as_bytes()].concat());
    let strings: Vec<Vec<u8>> = strings.collect();
    ENVIRONMENT.with_borrow_mut(|environment| {
        let is_set = *environment.environ.borrow() != environment.array;
        if !is_set && (environment.array.is_null() || environment.strings != strings) {
            let mut array: Vec<_> = strings.iter().map(|s| crate::c_string(s)).collect();
            array.push(Ptr::null());
            environment.array = Ptr::alloc_array(array.into_boxed_slice());
            *environment.environ.borrow_mut() = environment.array.clone();
            environment.strings = strings;
        }
        crate::AsPointer::as_pointer(&environment.environ)
    })
}

pub fn environ_unsafe() -> *mut *mut *mut c_char {
    unsafe extern "C" {
        static mut environ: *mut *mut c_char;
    }
    &raw mut environ
}
