// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};

pub struct FdRegistry {
    fds: Vec<Option<OwnedFd>>,
}

crate::thread::runtime_static! {
    static FD_REGISTRY: RefCell<FdRegistry> = RefCell::new(FdRegistry {
        fds: vec![
            std::io::stdin().as_fd().try_clone_to_owned().ok(),
            std::io::stdout().as_fd().try_clone_to_owned().ok(),
            std::io::stderr().as_fd().try_clone_to_owned().ok(),
        ],
    });
}

impl FdRegistry {
    pub fn register(fd: OwnedFd) -> i32 {
        FD_REGISTRY.with(|r| {
            let fds = &mut r.borrow_mut().fds;
            let mut idx = fd.as_raw_fd() as usize;
            // The number may be that of a copy made by replace.
            while fds.get(idx).is_some_and(Option::is_some) {
                idx += 1;
            }
            Self::set(fds, idx, fd);
            idx as i32
        })
    }

    fn set(fds: &mut Vec<Option<OwnedFd>>, idx: usize, fd: OwnedFd) {
        if fds.len() <= idx {
            fds.resize_with(idx + 1, || None);
        }
        fds[idx] = Some(fd);
    }

    /// Makes `new` refer to the file of `old`, like dup2.
    pub fn replace(old: i32, new: i32) -> std::io::Result<()> {
        let copy = Self::with_fd(old, |fd| fd.try_clone_to_owned())?;
        // Rust writes to the standard descriptors themselves.
        match new {
            0 => nix::unistd::dup2_stdin(&copy)?,
            1 => nix::unistd::dup2_stdout(&copy)?,
            2 => nix::unistd::dup2_stderr(&copy)?,
            _ => {}
        }
        FD_REGISTRY.with(|r| Self::set(&mut r.borrow_mut().fds, new as usize, copy));
        Ok(())
    }

    fn lookup(&self, fd: i32) -> BorrowedFd<'_> {
        self.fds
            .get(fd as usize)
            .and_then(|slot| slot.as_ref())
            .unwrap_or_else(|| panic!("ub: bad fd {fd}"))
            .as_fd()
    }

    pub fn with_fd<R>(fd: i32, f: impl FnOnce(BorrowedFd<'_>) -> R) -> R {
        FD_REGISTRY.with(|r| {
            let reg = r.borrow();
            f(reg.lookup(fd))
        })
    }

    pub fn with_fds<R>(fds: &[i32], f: impl FnOnce(&[BorrowedFd<'_>]) -> R) -> R {
        FD_REGISTRY.with(|r| {
            let reg = r.borrow();
            let borrowed: Vec<BorrowedFd<'_>> = fds.iter().map(|&fd| reg.lookup(fd)).collect();
            f(&borrowed)
        })
    }

    pub fn close(fd: i32) -> i32 {
        FD_REGISTRY.with(|r| {
            r.borrow_mut()
                .fds
                .get_mut(fd as usize)
                .and_then(|slot| slot.take())
                .unwrap_or_else(|| panic!("ub: bad fd {fd}"))
        });
        0
    }
}
