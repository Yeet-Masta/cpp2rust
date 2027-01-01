// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{Ptr, VaArg, VaArgGet, with_foreign_errno, without_foreign_turn};
use std::ffi::{CString, c_char};

pub fn c_waitpid(pid: i32, status: Ptr<i32>, options: i32) -> i32 {
    let mut value = 0;
    let result = without_foreign_turn(|| unsafe { libc::waitpid(pid, &mut value, options) });
    if result > 0 && !status.is_null() {
        status.write(value);
    }
    result
}

fn c_strings(array: Ptr<Ptr<i8>>) -> Vec<CString> {
    if array.is_null() {
        return Vec::new();
    }
    (0..)
        .map(|i| array.offset(i).read())
        .take_while(|string| !string.is_null())
        .map(c_string_of)
        .collect()
}

fn c_string_of(string: Ptr<i8>) -> CString {
    CString::new(string.to_c_u8_bytes()).expect("no zero is in a C string")
}

fn pointers(strings: &[CString]) -> Vec<*const c_char> {
    let strings = strings.iter().map(|string| string.as_ptr());
    strings.chain([std::ptr::null()]).collect()
}

fn run(path: Ptr<i8>, args: Vec<CString>, env: Option<Vec<CString>>, search: bool) -> i32 {
    let path = c_string_of(path);
    let args = pointers(&args);
    let env = env.as_deref().map(pointers);
    with_foreign_errno(|| unsafe {
        match (env, search) {
            (None, false) => libc::execv(path.as_ptr(), args.as_ptr()),
            (None, true) => libc::execvp(path.as_ptr(), args.as_ptr()),
            (Some(env), false) => libc::execve(path.as_ptr(), args.as_ptr(), env.as_ptr()),
            (Some(env), true) => libc::execvpe(path.as_ptr(), args.as_ptr(), env.as_ptr()),
        }
    })
}

/// execv and execvp, which use the environment of the program.
pub fn c_execv(path: Ptr<i8>, args: Ptr<Ptr<i8>>, search: bool) -> i32 {
    run(path, c_strings(args), None, search)
}

/// execve and execvpe.
pub fn c_execve(path: Ptr<i8>, args: Ptr<Ptr<i8>>, env: Ptr<Ptr<i8>>, search: bool) -> i32 {
    run(path, c_strings(args), Some(c_strings(env)), search)
}

#[cfg(target_os = "linux")]
pub fn c_execveat(
    dir: i32,
    path: Ptr<i8>,
    (args, env): (Ptr<Ptr<i8>>, Ptr<Ptr<i8>>),
    flags: i32,
) -> i32 {
    let (path, args, env) = (c_string_of(path), c_strings(args), c_strings(env));
    let (args, env) = (pointers(&args), pointers(&env));
    with_foreign_errno(|| unsafe {
        let (args, env) = (args.as_ptr(), env.as_ptr());
        libc::syscall(libc::SYS_execveat, dir, path.as_ptr(), args, env, flags) as i32
    })
}

/// execl, execlp and execle. The arguments end with a null pointer.
pub fn c_execl(path: Ptr<i8>, first: Ptr<i8>, va: &[VaArg], search: bool, has_env: bool) -> i32 {
    let mut rest = va.iter();
    let mut args = Vec::new();
    let mut next = first;
    while !next.is_null() {
        args.push(c_string_of(next));
        next = Ptr::<i8>::get(rest.next().expect("ub: the arguments have no end"));
    }
    let env = has_env.then(|| {
        c_strings(Ptr::<Ptr<i8>>::get(
            rest.next().expect("ub: execle has no environment"),
        ))
    });
    run(path, args, env, search)
}

/// The functions of the unsafe model.
pub mod unsafe_exec {
    use crate::{VaArg, VaArgGet};
    use std::ffi::c_char;

    /// # Safety
    /// Same contract as C's `execl`, `execlp` and `execle`.
    pub unsafe fn execl(
        path: *const c_char,
        first: *const c_char,
        va: &[VaArg],
        search: bool,
        has_env: bool,
    ) -> i32 {
        let mut rest = va.iter();
        let mut args = vec![first];
        while !args[args.len() - 1].is_null() {
            args.push(<*const c_char>::get(
                rest.next().expect("ub: the arguments have no end"),
            ));
        }
        unsafe {
            if has_env {
                let env = rest.next().expect("ub: execle has no environment");
                libc::execve(path, args.as_ptr(), <*const *const c_char>::get(env))
            } else if search {
                libc::execvp(path, args.as_ptr())
            } else {
                libc::execv(path, args.as_ptr())
            }
        }
    }
}

/// Also vfork, whose child returns from this function, so it needs its own
/// stack.
pub fn c_fork() -> i32 {
    crate::with_fork_handlers(|| with_foreign_errno(crate::thread::fork_process))
}

/// The signal, code, process, user and status of the child, and the result.
pub fn wait_for_child(kind: i32, id: u32, options: i32) -> ([i32; 5], i32) {
    let mut info = unsafe { std::mem::zeroed::<libc::siginfo_t>() };
    let result = unsafe { libc::waitid(kind as _, id, &mut info, options) };
    let (pid, uid, status) = unsafe { (info.si_pid(), info.si_uid(), info.si_status()) };
    let fields = [info.si_signo, info.si_code, pid, uid as i32, status];
    (fields, result)
}
