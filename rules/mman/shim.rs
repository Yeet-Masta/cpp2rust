// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AnyPtr, FdRegistry, Ptr, c_aligned_alloc, c_status, cpp2rust_errno, thread::runtime_static,
};
use std::cell::RefCell;
use std::os::fd::OwnedFd;

// The memory of a mapping is allocated like that of malloc. That of a file is
// read from it, and if the mapping is shared and the program may write to it,
// is written to the file by msync and munmap. Other processes don't see the
// changes before.
struct Mapping {
    memory: Ptr<u8>,
    // The bytes that were last read from the file or written to it.
    shared: Option<(OwnedFd, i64, Vec<u8>)>,
}

runtime_static! {
    static MAPPINGS: RefCell<Vec<Mapping>> = RefCell::new(Vec::new());
}

impl Mapping {
    fn write_back(&mut self) -> nix::Result<()> {
        let Some((file, offset, bytes)) = &mut self.shared else {
            return Ok(());
        };
        let mut now = vec![0; bytes.len()];
        self.memory
            .with_slice(now.len(), |memory| now.copy_from_slice(memory));
        // Only the pages that the program changed.
        for (i, (new, old)) in now.chunks(4096).zip(bytes.chunks(4096)).enumerate() {
            if new != old {
                nix::sys::uio::pwrite(&*file, new, *offset + i as i64 * 4096)?;
            }
        }
        *bytes = now;
        Ok(())
    }
}

pub fn c_mmap(
    address: AnyPtr,
    size: usize,
    protection: i32,
    flags: i32,
    fd: i32,
    offset: i64,
) -> AnyPtr {
    let fail = |error: i32| {
        cpp2rust_errno().write(error);
        AnyPtr::from_int(usize::MAX)
    };
    let kind = flags & (libc::MAP_SHARED | libc::MAP_PRIVATE);
    if size == 0 || kind == 0 {
        return fail(libc::EINVAL);
    }
    if flags & libc::MAP_FIXED != 0 && !address.is_null() {
        // The address isn't one of the runtime.
        return fail(libc::ENOTSUP);
    }
    let memory = c_aligned_alloc(4096, size.next_multiple_of(4096));
    let bytes = memory.reinterpret_cast::<u8>();
    let mut shared = None;
    if flags & libc::MAP_ANONYMOUS == 0 {
        let mut contents = vec![0; size];
        let read = FdRegistry::with_fd(fd, |fd| {
            let mut length = 0;
            while length < size {
                match nix::sys::uio::pread(fd, &mut contents[length..], offset + length as i64)? {
                    0 => break,
                    n => length += n,
                }
            }
            fd.try_clone_to_owned()
                .map(|file| (file, length))
                .map_err(|_| nix::errno::Errno::EMFILE)
        });
        let (file, length) = match read {
            Ok(read) => read,
            Err(error) => {
                crate::c_free(memory);
                return fail(error as i32);
            }
        };
        bytes.with_slice_mut(size, |memory| memory.copy_from_slice(&contents));
        if kind != libc::MAP_PRIVATE && protection & libc::PROT_WRITE != 0 {
            contents.truncate(length);
            shared = Some((file, offset, contents));
        }
    }
    MAPPINGS.with(|mappings| {
        mappings.borrow_mut().push(Mapping {
            memory: bytes,
            shared,
        })
    });
    memory
}

pub fn c_msync(address: AnyPtr, _size: usize, _flags: i32) -> i32 {
    let address = address.reinterpret_cast::<u8>();
    MAPPINGS.with(|mappings| {
        let mut mappings = mappings.borrow_mut();
        let mapping = mappings.iter_mut().find(|m| contains(m, &address));
        match mapping {
            Some(mapping) => c_status(mapping.write_back()),
            None => c_status(Err(nix::errno::Errno::ENOMEM)),
        }
    })
}

fn contains(mapping: &Mapping, address: &Ptr<u8>) -> bool {
    (0..mapping.memory.len()).contains(&address.to_int().wrapping_sub(mapping.memory.to_int()))
}

/// The memory is freed once all of it is unmapped at once.
pub fn c_munmap(address: AnyPtr, size: usize) -> i32 {
    let address = address.reinterpret_cast::<u8>();
    let (mapping, status) = MAPPINGS.with(|mappings| {
        let mut mappings = mappings.borrow_mut();
        let Some(index) = mappings.iter().position(|m| contains(m, &address)) else {
            return (None, 0);
        };
        let status = c_status(mappings[index].write_back());
        let whole =
            address == mappings[index].memory && size.next_multiple_of(4096) >= address.len();
        (whole.then(|| mappings.swap_remove(index)), status)
    });
    if let Some(mapping) = mapping {
        mapping.memory.delete();
    }
    status
}

/// A mapping that grows moves to new memory.
// Pointers to variadic functions take the further arguments in a box.
#[cfg(target_os = "linux")]
#[allow(clippy::boxed_local)]
pub fn c_mremap(
    address: AnyPtr,
    old_size: usize,
    new_size: usize,
    flags: i32,
    _va: Box<[crate::VaArg]>,
) -> AnyPtr {
    let fail = |error: i32| {
        cpp2rust_errno().write(error);
        AnyPtr::from_int(usize::MAX)
    };
    let old = address.reinterpret_cast::<u8>();
    if new_size == 0 || flags & !libc::MREMAP_MAYMOVE != 0 {
        return fail(libc::EINVAL);
    }
    if new_size.next_multiple_of(4096) <= old_size.next_multiple_of(4096) {
        return address;
    }
    if flags & libc::MREMAP_MAYMOVE == 0 {
        return fail(libc::ENOMEM);
    }
    let file = MAPPINGS.with(|mappings| {
        let mut mappings = mappings.borrow_mut();
        let mapping = mappings.iter_mut().find(|m| m.memory == old)?;
        // Only a shared mapping has a file to read the rest from.
        let _ = mapping.write_back();
        let (file, offset, _) = mapping.shared.as_ref()?;
        Some((file.try_clone().ok()?, *offset))
    });
    let protection = libc::PROT_READ | libc::PROT_WRITE;
    let new = match &file {
        Some((file, offset)) => {
            let fd = std::os::fd::AsRawFd::as_raw_fd(file);
            c_mmap(
                AnyPtr::default(),
                new_size,
                protection,
                libc::MAP_SHARED,
                fd,
                *offset,
            )
        }
        None => {
            let flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS;
            c_mmap(AnyPtr::default(), new_size, protection, flags, -1, 0)
        }
    };
    if file.is_none() {
        let size = old_size.min(old.len());
        let bytes = old.with_slice(size, <[u8]>::to_vec);
        new.reinterpret_cast::<u8>()
            .with_slice_mut(size, |memory| memory.copy_from_slice(&bytes));
    }
    c_munmap(address, old_size);
    new
}

/// All the pages are in memory.
#[cfg(target_os = "linux")]
pub fn c_mincore(size: usize, pages: Ptr<u8>) -> i32 {
    for i in 0..size.div_ceil(4096) {
        pages.offset(i).write(1);
    }
    0
}
