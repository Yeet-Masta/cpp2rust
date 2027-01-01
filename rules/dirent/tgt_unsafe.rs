// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn t1() -> *mut ::libc::DIR {
    std::ptr::null_mut()
}

unsafe fn t2() -> ::libc::dirent {
    std::mem::zeroed()
}

fn t3() -> ::libc::DIR {
    unimplemented!()
}

unsafe fn f1(a0: *const libc::c_char) -> *mut ::libc::DIR {
    libc::opendir(a0)
}

unsafe fn f2(a0: *mut ::libc::DIR) -> *mut ::libc::dirent {
    libc::readdir(a0)
}

unsafe fn f3(a0: *mut ::libc::DIR) -> i32 {
    libc::closedir(a0)
}

unsafe extern "C" {
    fn f4(a0: *mut ::libc::DIR);
    fn f5(a0: *mut ::libc::DIR) -> i64;
    fn f6(a0: *mut ::libc::DIR, a1: i64);
    fn f7(a0: i32) -> *mut ::libc::DIR;
}

unsafe fn f8(
    a0: *const libc::c_char,
    a1: *mut *mut *mut ::libc::dirent,
    a2: Option<unsafe fn(*const ::libc::dirent) -> i32>,
    a3: Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
) -> i32 {
    libcc2rs::unsafe_dirent::scandir(
        a0,
        a1,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*const ::libc::dirent) -> i32>,
        >(a2),
        std::mem::transmute::<
            Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
        >(a3),
    )
}

unsafe fn f9(a0: *mut *const ::libc::dirent, a1: *mut *const ::libc::dirent) -> i32 {
    libcc2rs::unsafe_dirent::alphasort(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f12(a0: *mut *const ::libc::dirent, a1: *mut *const ::libc::dirent) -> i32 {
    libcc2rs::unsafe_dirent::versionsort(a0, a1)
}
