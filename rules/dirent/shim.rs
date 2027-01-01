// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, Record, TriviallyCopyable, ZeroInitialization, size_of_field};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};
use crate::{FdRegistry, FnPtr, Ptr, c_status};
use std::cell::Cell;
use std::mem::{offset_of, size_of};
use std::os::fd::{AsFd, AsRawFd};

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
#[byte_size(size_of::<::libc::dirent>())]
pub struct Dirent {
    #[offset(offset_of!(::libc::dirent, d_ino))]
    pub d_ino: u64,
    #[cfg_attr(target_os = "linux", offset(offset_of!(::libc::dirent, d_off)))]
    #[cfg_attr(target_os = "macos", offset(offset_of!(::libc::dirent, d_seekoff)))]
    pub d_off: i64,
    #[offset(offset_of!(::libc::dirent, d_reclen))]
    pub d_reclen: u16,
    #[offset(offset_of!(::libc::dirent, d_type))]
    pub d_type: u8,
    #[offset(offset_of!(::libc::dirent, d_name))]
    #[byte_size(size_of_field!(::libc::dirent, d_name))]
    #[array_len(size_of_field!(::libc::dirent, d_name))]
    pub d_name: Box<[i8]>,
}

impl Dirent {
    pub fn from_entry(ino: u64, name: &[u8], d_type: u8) -> Self {
        let mut de = Dirent {
            d_ino: ino,
            d_type,
            ..Dirent::default()
        };
        {
            let nm = &mut de.d_name;
            let n = name.len().min(nm.len() - 1);
            for (d, &c) in nm.iter_mut().zip(&name[..n]) {
                *d = c as i8;
            }
            nm[n] = 0;
        }
        de
    }
}

pub struct CDir {
    pub entries: Vec<(u64, Vec<u8>, u8)>,
    pub pos: Cell<usize>,
    file: Option<std::os::fd::OwnedFd>,
}

impl CDir {
    pub fn from_dir(dir: nix::dir::Dir) -> Self {
        let file = dir.as_fd().try_clone_to_owned().ok();
        let mut entries: Vec<(u64, Vec<u8>, u8)> = Vec::new();
        for ent in dir.into_iter().flatten() {
            let ty = match ent.file_type() {
                Some(nix::dir::Type::Fifo) => ::libc::DT_FIFO,
                Some(nix::dir::Type::CharacterDevice) => ::libc::DT_CHR,
                Some(nix::dir::Type::Directory) => ::libc::DT_DIR,
                Some(nix::dir::Type::BlockDevice) => ::libc::DT_BLK,
                Some(nix::dir::Type::File) => ::libc::DT_REG,
                Some(nix::dir::Type::Symlink) => ::libc::DT_LNK,
                Some(nix::dir::Type::Socket) => ::libc::DT_SOCK,
                None => ::libc::DT_UNKNOWN,
            };
            entries.push((ent.ino(), ent.file_name().to_bytes().to_vec(), ty));
        }
        Self {
            entries,
            pos: Cell::new(0),
            file,
        }
    }
}

pub fn c_dirfd(dir: Ptr<CDir>) -> i32 {
    dir.with(|dir| dir.file.as_ref().map_or(-1, |file| file.as_raw_fd()))
}

impl ByteRepr for CDir {
    const IS_OBJECT: bool = true;
}

impl ByteRepr for ::libc::dirent {}

crate::constructor::impl_trivial_copy_move!(::libc::dirent,);

crate::constructor::impl_default_by_zeroed!(::libc::dirent,);

pub fn c_fdopendir(fd: i32) -> Ptr<CDir> {
    let dir = FdRegistry::with_fd(fd, |fd| fd.try_clone_to_owned())
        .and_then(|fd| nix::dir::Dir::from_fd(fd).map_err(Into::into));
    let mut result = Ptr::null();
    c_status(dir.map(|dir| result = Ptr::alloc(CDir::from_dir(dir))));
    result
}

type Compare = FnPtr<fn(Ptr<Ptr<Dirent>>, Ptr<Ptr<Dirent>>) -> i32>;

/// Without functions, scandir takes all the entries and doesn't sort them.
pub fn c_scandir(
    path: Ptr<i8>,
    list: Ptr<Ptr<Ptr<Dirent>>>,
    filter: FnPtr<fn(Ptr<Dirent>) -> i32>,
    compare: Compare,
) -> i32 {
    let dir = path.with_c_bytes(|path| {
        nix::dir::Dir::open(
            path,
            nix::fcntl::OFlag::O_RDONLY,
            nix::sys::stat::Mode::empty(),
        )
    });
    let dir = match dir {
        Ok(dir) => CDir::from_dir(dir),
        Err(error) => return c_status(Err(error)),
    };
    let mut entries = Vec::new();
    for (ino, name, kind) in &dir.entries {
        let entry = Ptr::alloc(Dirent::from_entry(*ino, name, *kind));
        if filter.is_null() || filter.call(entry.clone()) != 0 {
            entries.push(entry);
        } else {
            entry.delete();
        }
    }
    if !compare.is_null() {
        // The function takes pointers to elements of an array.
        entries.sort_by(|a, b| {
            let pair = Ptr::alloc_array(vec![a.clone(), b.clone()].into_boxed_slice());
            let order = compare.call(pair.clone(), pair.offset(1)).cmp(&0);
            pair.delete();
            order
        });
    }
    let count = entries.len() as i32;
    list.write(Ptr::alloc_array(entries.into_boxed_slice()));
    count
}

fn name_of(entry: Ptr<Ptr<Dirent>>) -> std::ffi::CString {
    entry.read().with(|entry| {
        let name = entry.d_name.iter().map(|&c| c as u8);
        let name: Vec<u8> = name.take_while(|&c| c != 0).collect();
        std::ffi::CString::new(name).expect("no zero is in a C string")
    })
}

pub fn c_alphasort(a: Ptr<Ptr<Dirent>>, b: Ptr<Ptr<Dirent>>) -> i32 {
    unsafe { libc::strcoll(name_of(a).as_ptr(), name_of(b).as_ptr()) }
}

#[cfg(target_os = "linux")]
pub fn c_versionsort(a: Ptr<Ptr<Dirent>>, b: Ptr<Ptr<Dirent>>) -> i32 {
    unsafe { crate::c_api::strverscmp(name_of(a).as_ptr(), name_of(b).as_ptr()) }
}

/// The functions of the unsafe model.
pub mod unsafe_dirent {
    use libc::{c_char, dirent};

    unsafe extern "C" {
        pub fn scandir(
            path: *const c_char,
            list: *mut *mut *mut dirent,
            filter: Option<extern "C" fn(*const dirent) -> i32>,
            compare: Option<extern "C" fn(*mut *const dirent, *mut *const dirent) -> i32>,
        ) -> i32;
        pub fn alphasort(a: *mut *const dirent, b: *mut *const dirent) -> i32;
        #[cfg(target_os = "linux")]
        pub fn versionsort(a: *mut *const dirent, b: *mut *const dirent) -> i32;
    }
}

pub fn c_readdir_r(dir: Ptr<CDir>, entry: Ptr<Dirent>, result: Ptr<Ptr<Dirent>>) -> i32 {
    let next = dir.with(|dir| {
        let (ino, name, kind) = dir.entries.get(dir.pos.get())?;
        dir.pos.set(dir.pos.get() + 1);
        Some(Dirent::from_entry(*ino, name, *kind))
    });
    match next {
        Some(next) => {
            entry.write(next);
            result.write(entry);
        }
        None => result.write(Ptr::null()),
    }
    0
}
