// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Ptr<libcc2rs::CDir> {
    Ptr::null()
}

fn t2() -> libcc2rs::Dirent {
    Default::default()
}

fn f1(a0: Ptr<i8>) -> Ptr<CDir> {
    match a0.with_c_bytes(|__path| {
        nix::dir::Dir::open(
            __path,
            nix::fcntl::OFlag::O_RDONLY,
            nix::sys::stat::Mode::empty(),
        )
    }) {
        Ok(__dir) => Ptr::alloc(CDir::from_dir(__dir)),
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            Ptr::null()
        }
    }
}

fn f2(a0: Ptr<CDir>) -> Ptr<Dirent> {
    a0.with(|__d| {
        let __i = __d.pos.get();
        if __i >= __d.entries.len() {
            Ptr::null()
        } else {
            __d.pos.set(__i + 1);
            let __e = &__d.entries[__i];
            Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
        }
    })
}

fn f3(a0: Ptr<CDir>) -> i32 {
    a0.delete();
    0
}

fn f4(a0: Ptr<CDir>) {
    a0.with(|__d| __d.pos.set(0))
}

fn f5(a0: Ptr<CDir>) -> i64 {
    a0.with(|__d| __d.pos.get() as i64)
}

fn f6(a0: Ptr<CDir>, a1: i64) {
    let __pos = a1 as usize;
    a0.with(|__d| __d.pos.set(__pos))
}

fn f7(a0: i32) -> Ptr<CDir> {
    libcc2rs::c_fdopendir(a0)
}

fn f8(
    a0: Ptr<i8>,
    a1: Ptr<Ptr<Ptr<Dirent>>>,
    a2: FnPtr<fn(Ptr<Dirent>) -> i32>,
    a3: FnPtr<fn(Ptr<Ptr<Dirent>>, Ptr<Ptr<Dirent>>) -> i32>,
) -> i32 {
    libcc2rs::c_scandir(a0, a1, a2, a3)
}

fn f9(a0: Ptr<Ptr<Dirent>>, a1: Ptr<Ptr<Dirent>>) -> i32 {
    libcc2rs::c_alphasort(a0, a1)
}

fn f10(a0: Ptr<CDir>, a1: Ptr<Dirent>, a2: Ptr<Ptr<Dirent>>) -> i32 {
    libcc2rs::c_readdir_r(a0, a1, a2)
}

fn f11(a0: Ptr<CDir>) -> i32 {
    libcc2rs::c_dirfd(a0)
}

#[cfg(target_os = "linux")]
fn f12(a0: Ptr<Ptr<Dirent>>, a1: Ptr<Ptr<Dirent>>) -> i32 {
    libcc2rs::c_versionsort(a0, a1)
}
