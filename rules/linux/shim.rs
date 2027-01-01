// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![cfg(target_os = "linux")]

use crate::thread::runtime_static;
use crate::{AnyPtr, Ptr, VaArg, VaArgGet, with_foreign_errno};
use std::cell::RefCell;
use std::ffi::CString;

fn c_string_of(string: Ptr<i8>) -> Option<CString> {
    (!string.is_null())
        .then(|| CString::new(string.to_c_u8_bytes()).expect("no zero is in a C string"))
}

fn pointer_to(string: &Option<CString>) -> *const libc::c_char {
    string.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())
}

pub fn c_prctl(option: i32, va: &[VaArg]) -> i32 {
    match option {
        libc::PR_SET_NAME => {
            let name = c_string_of(Ptr::<i8>::get(&va[0]));
            with_foreign_errno(|| unsafe { libc::prctl(option, pointer_to(&name)) })
        }
        libc::PR_GET_NAME => {
            let mut name = [0_u8; 16];
            let result = with_foreign_errno(|| unsafe { libc::prctl(option, name.as_mut_ptr()) });
            let end = name.iter().position(|&c| c == 0).unwrap_or(15);
            let to = Ptr::<i8>::get(&va[0]);
            for (i, &c) in name[..=end].iter().enumerate() {
                to.offset(i).write(c as i8);
            }
            result
        }
        libc::PR_GET_PDEATHSIG
        | libc::PR_GET_CHILD_SUBREAPER
        | libc::PR_GET_TSC
        | libc::PR_GET_UNALIGN
        | libc::PR_GET_ENDIAN
        | libc::PR_GET_FPEMU
        | libc::PR_GET_FPEXC => {
            let mut value = 0_i32;
            let result = with_foreign_errno(|| unsafe { libc::prctl(option, &raw mut value) });
            if result >= 0 {
                Ptr::<i32>::get(&va[0]).write(value);
            }
            result
        }
        _ => {
            let mut args = [0_u64; 4];
            for (to, from) in args.iter_mut().zip(va) {
                *to = match from {
                    VaArg::Ptr(pointer) if !pointer.is_null() => {
                        panic!("prctl: the pointer of option {option} isn't supported")
                    }
                    VaArg::Ptr(_) => 0,
                    _ => u64::get(from),
                };
            }
            let [a, b, c, d] = args;
            with_foreign_errno(|| unsafe { libc::prctl(option, a, b, c, d) })
        }
    }
}

// The argument of semctl may be the union or one of its members.
fn semaphore_value(arg: &VaArg) -> i32 {
    match arg {
        VaArg::Object(object) => object.reinterpret_cast::<i32>().read(),
        _ => i32::get(arg),
    }
}

fn semaphore_pointer(arg: &VaArg) -> AnyPtr {
    match arg {
        VaArg::Object(object) => object.reinterpret_cast::<AnyPtr>().read(),
        _ => AnyPtr::get(arg),
    }
}

// Calls the function with a copy of the object.
fn with_copy<T: Copy>(object: AnyPtr, call: impl FnOnce(*mut T) -> i32) -> i32 {
    let object = object.reinterpret_cast::<u8>();
    object.with_slice_mut(size_of::<T>(), |bytes| {
        let pointer = bytes.as_mut_ptr().cast::<T>();
        // SAFETY: the structures of the kernel only consist of integers.
        unsafe {
            let mut copy = pointer.read_unaligned();
            let result = with_foreign_errno(|| call(&mut copy));
            pointer.write_unaligned(copy);
            result
        }
    })
}

pub fn c_semctl(id: i32, number: i32, command: i32, va: &[VaArg]) -> i32 {
    match command {
        libc::SETVAL => {
            let value = semaphore_value(&va[0]);
            with_foreign_errno(|| unsafe { libc::semctl(id, number, command, value) })
        }
        libc::GETALL | libc::SETALL => {
            // SAFETY: the function initializes the structure.
            let mut info = unsafe { std::mem::zeroed::<libc::semid_ds>() };
            let result = with_foreign_errno(|| unsafe {
                libc::semctl(id, number, libc::IPC_STAT, &raw mut info)
            });
            if result < 0 {
                return result;
            }
            let values = semaphore_pointer(&va[0]).reinterpret_cast::<u16>();
            let mut copy = vec![0_u16; info.sem_nsems as usize];
            if command == libc::SETALL {
                for (i, value) in copy.iter_mut().enumerate() {
                    *value = values.offset(i).read();
                }
            }
            let result = with_foreign_errno(|| unsafe {
                libc::semctl(id, number, command, copy.as_mut_ptr())
            });
            if result >= 0 && command == libc::GETALL {
                for (i, value) in copy.into_iter().enumerate() {
                    values.offset(i).write(value);
                }
            }
            result
        }
        libc::IPC_STAT | libc::IPC_SET | libc::SEM_STAT | libc::SEM_STAT_ANY => {
            with_copy::<libc::semid_ds>(semaphore_pointer(&va[0]), |info| unsafe {
                libc::semctl(id, number, command, info)
            })
        }
        libc::IPC_INFO | libc::SEM_INFO => {
            with_copy::<libc::seminfo>(semaphore_pointer(&va[0]), |info| unsafe {
                libc::semctl(id, number, command, info)
            })
        }
        _ => with_foreign_errno(|| unsafe { libc::semctl(id, number, command) }),
    }
}

pub fn c_mount(source: Ptr<i8>, target: Ptr<i8>, kind: Ptr<i8>, flags: u64, data: AnyPtr) -> i32 {
    // All file systems have a string as their data but those of the network.
    let data = c_string_of(data.reinterpret_cast::<i8>());
    let [source, target, kind] = [source, target, kind].map(c_string_of);
    with_foreign_errno(|| unsafe {
        libc::mount(
            pointer_to(&source),
            pointer_to(&target),
            pointer_to(&kind),
            flags,
            pointer_to(&data).cast(),
        )
    })
}

/// The fields of struct mallinfo2, of the allocator of C.
pub fn allocation_statistics() -> [u64; 10] {
    #[cfg(target_env = "gnu")]
    // SAFETY: the structure consists of ten integers.
    return unsafe { std::mem::transmute::<libc::mallinfo2, [u64; 10]>(libc::mallinfo2()) };
    #[cfg(not(target_env = "gnu"))]
    [0; 10]
}

/// getutxent, getutxid, getutxline or pututxline, by number.
///
/// # Safety
///
/// Same contract as these.
pub unsafe fn find_login(function: i32, key: *const libc::c_void) -> *const libc::utmpx {
    let key = key.cast();
    unsafe {
        match function {
            0 => libc::getutxent(),
            1 => libc::getutxid(key),
            2 => libc::getutxline(key),
            _ => libc::pututxline(key),
        }
    }
}

pub fn c_utmp(function: i32, key: AnyPtr, entry: AnyPtr) -> i32 {
    const SIZE: usize = size_of::<libc::utmpx>();
    // SAFETY: the structure only consists of integers.
    let mut copy = unsafe { std::mem::zeroed::<libc::utmpx>() };
    if !key.is_null() {
        key.reinterpret_cast::<u8>()
            .with_slice(SIZE, |bytes| unsafe {
                copy = bytes.as_ptr().cast::<libc::utmpx>().read_unaligned();
            });
    }
    let found = with_foreign_errno(|| unsafe { find_login(function, (&raw const copy).cast()) });
    if found.is_null() {
        return 0;
    }
    entry
        .reinterpret_cast::<u8>()
        .with_slice_mut(SIZE, |bytes| unsafe {
            bytes.copy_from_slice(std::slice::from_raw_parts(found.cast(), SIZE));
        });
    1
}

/// Calls the kernel. It gets a copy of what each pointer points to, up to the
/// end of the object, and the program what the kernel changed. A call that
/// keeps a pointer, or whose arguments point to structures with pointers,
/// doesn't work.
pub fn c_syscall(number: i64, va: &[VaArg]) -> i64 {
    let mut args = [0_i64; 6];
    let mut objects = Vec::new();
    for (to, from) in args.iter_mut().zip(va) {
        *to = match from {
            VaArg::Ptr(pointer) if pointer.is_null() => 0,
            VaArg::Ptr(pointer) => {
                let object = pointer.reinterpret_cast::<u8>();
                let bytes = object.with_slice(object.len(), <[u8]>::to_vec);
                // Aligned as the kernel may expect.
                let mut copy = vec![0_u128; bytes.len().div_ceil(16).max(1)];
                // SAFETY: the copy is at least as large.
                unsafe {
                    copy.as_mut_ptr()
                        .cast::<u8>()
                        .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
                }
                let address = copy.as_mut_ptr() as i64;
                objects.push((object, bytes, copy));
                address
            }
            _ => i64::get(from),
        };
    }
    let [a, b, c, d, e, f] = args;
    // SAFETY: the pointers are to the copies.
    let result = with_foreign_errno(|| {
        crate::without_foreign_turn(|| unsafe { libc::syscall(number, a, b, c, d, e, f) })
    });
    for (object, before, copy) in objects {
        // SAFETY: the copy is at least as large.
        let after = unsafe { std::slice::from_raw_parts(copy.as_ptr().cast::<u8>(), before.len()) };
        if after != before {
            object.with_slice_mut(after.len(), |to| to.copy_from_slice(after));
        }
    }
    result
}

/// # Safety
///
/// The events have to have the size.
pub unsafe fn wait_for_events(
    fd: i32,
    events: *mut libc::c_void,
    size: i32,
    nanoseconds: i64,
    mask: Option<u64>,
) -> i32 {
    unsafe {
        let mut set = std::mem::zeroed::<libc::sigset_t>();
        if let Some(mask) = mask {
            (&raw mut set).cast::<u64>().write(mask);
        }
        let set = mask.map_or(std::ptr::null(), |_| &raw const set);
        if nanoseconds > 0 && nanoseconds % 1_000_000 != 0 {
            let time = libc::timespec {
                tv_sec: nanoseconds / 1_000_000_000,
                tv_nsec: nanoseconds % 1_000_000_000,
            };
            return libc::syscall(
                libc::SYS_epoll_pwait2,
                fd,
                events,
                size,
                &time,
                set,
                8_usize,
            ) as i32;
        }
        let time = if nanoseconds < 0 {
            -1
        } else {
            i32::try_from(nanoseconds / 1_000_000).unwrap_or(i32::MAX)
        };
        libc::epoll_pwait(fd, events.cast(), size, time, set)
    }
}

pub fn c_epoll_pwait(
    fd: i32,
    events: AnyPtr,
    size: i32,
    nanoseconds: i64,
    mask: Option<u64>,
) -> i32 {
    let size = size.max(0) as usize;
    let mut found = vec![libc::epoll_event { events: 0, u64: 0 }; size];
    let count = with_foreign_errno(|| {
        crate::without_foreign_turn(|| unsafe {
            wait_for_events(
                fd,
                found.as_mut_ptr().cast(),
                size as i32,
                nanoseconds,
                mask,
            )
        })
    });
    if count > 0 {
        let bytes = count as usize * size_of::<libc::epoll_event>();
        // SAFETY: the structure is packed, and the kernel has written it.
        let found = unsafe { std::slice::from_raw_parts(found.as_ptr().cast::<u8>(), bytes) };
        events
            .reinterpret_cast::<u8>()
            .with_slice_mut(bytes, |to| to.copy_from_slice(found));
    }
    count
}

runtime_static! {
    // The message that dlerror gives next.
    static ERROR: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

fn set_error(name: Ptr<i8>, message: &str) -> AnyPtr {
    let mut text = if name.is_null() {
        b"main program".to_vec()
    } else {
        name.to_c_u8_bytes()
    };
    text.extend(message.bytes());
    ERROR.with(|error| *error.borrow_mut() = Some(text));
    AnyPtr::default()
}

/// The code of a shared library can't use the objects of the program, so that
/// none can be opened.
pub fn c_dlopen(name: Ptr<i8>) -> AnyPtr {
    set_error(name, ": cannot open shared object file: Not supported")
}

pub fn c_dlsym(name: Ptr<i8>) -> AnyPtr {
    set_error(name, ": undefined symbol")
}

pub fn c_dlerror() -> Ptr<i8> {
    let message = ERROR.with(|error| error.borrow_mut().take());
    message.map_or(Ptr::null(), |message| Ptr::alloc_c_str(&message))
}
