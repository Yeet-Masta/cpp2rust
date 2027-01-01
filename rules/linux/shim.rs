// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![cfg(target_os = "linux")]

use crate::{AnyPtr, Ptr, VaArg, VaArgGet, with_foreign_errno};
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
