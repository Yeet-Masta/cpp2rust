// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f2(a0: AnyPtr) {
    libcc2rs::c_free(a0)
}

fn f3(a0: usize) -> AnyPtr {
    libcc2rs::c_malloc(a0)
}

fn f4(a0: AnyPtr, a1: usize) -> AnyPtr {
    libcc2rs::c_realloc(a0, a1)
}

fn f5(a0: usize, a1: usize) -> AnyPtr {
    libcc2rs::c_calloc(a0, a1)
}

fn f6(a0: Ptr<i8>) -> Ptr<i8> {
    use ::std::os::unix::ffi::OsStrExt;
    match a0.with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name))) {
        Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
        None => Ptr::null(),
    }
}

fn f9(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    match a0.with_c_os_str(|__path| ::std::fs::canonicalize(__path)) {
        Ok(__p) => {
            let mut __bytes = __p.into_os_string().into_encoded_bytes();
            __bytes.push(0);
            if a1.is_null() {
                Ptr::alloc_array(CChar::from_byte_vec(__bytes).into_boxed_slice())
            } else {
                a1.write_c_bytes(&__bytes);
                a1
            }
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            Ptr::null()
        }
    }
}

fn f7(
    a0: AnyPtr,
    a1: AnyPtr,
    a2: usize,
    a3: usize,
    a4: FnPtr<fn(AnyPtr, AnyPtr) -> i32>,
) -> AnyPtr {
    let __base = a1.reinterpret_cast::<u8>();
    let mut __lo: isize = 0;
    let mut __hi: isize = a2 as isize - 1;
    let mut __found = AnyPtr::default();
    while __lo <= __hi && __found.is_null() {
        let __mid = __lo + (__hi - __lo) / 2;
        let __elem = __base.offset(__mid as usize * a3);
        let __r = a4.call(a0.clone(), __elem.to_any());
        if __r == 0 {
            __found = __elem.to_any();
        } else if __r < 0 {
            __hi = __mid - 1;
        } else {
            __lo = __mid + 1;
        }
    }
    __found
}

fn f8(a0: AnyPtr, a1: usize, a2: usize, a3: FnPtr<fn(AnyPtr, AnyPtr) -> i32>) {
    let __compare = a3;
    libcc2rs::c_sort(a0, a1, a2, |__a, __b| __compare.call(__a, __b))
}

fn f11(a0: Ptr<i8>) -> i32 {
    libcc2rs::c_strtol(a0, Ptr::null(), 10) as i32
}

fn f12(a0: Ptr<i8>) -> i64 {
    libcc2rs::c_strtol(a0, Ptr::null(), 10)
}

fn f13(a0: Ptr<i8>) -> i64 {
    libcc2rs::c_strtol(a0, Ptr::null(), 10)
}

fn f14(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> i64 {
    libcc2rs::c_strtol(a0, a1, a2)
}

fn f15(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> u64 {
    libcc2rs::c_strtoul(a0, a1, a2)
}

fn f16(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> i64 {
    libcc2rs::c_strtol(a0, a1, a2)
}

fn f17(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> u64 {
    libcc2rs::c_strtoul(a0, a1, a2)
}

fn f18(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>) -> f64 {
    libcc2rs::c_strtod(a0, a1)
}

fn f19(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>) -> f32 {
    libcc2rs::c_strtof(a0, a1)
}

fn f24(a0: Ptr<i8>) -> f64 {
    libcc2rs::c_strtod(a0, Ptr::null())
}

fn f25(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>) -> f64 {
    libcc2rs::c_strtod(a0, a1)
}

fn f34(a0: Ptr<u32>) -> i32 {
    libcc2rs::c_rand_r(a0)
}

fn f35(a0: usize, a1: usize) -> AnyPtr {
    libcc2rs::c_aligned_alloc(a0, a1)
}

fn f36(a0: Ptr<AnyPtr>, a1: usize, a2: usize) -> i32 {
    libcc2rs::c_posix_memalign(a0, a1, a2)
}

fn f37(a0: Ptr<i8>, a1: Ptr<i8>, a2: i32) -> i32 {
    libcc2rs::c_setenv(a0, a1, a2)
}

fn f38(a0: Ptr<i8>) -> i32 {
    libcc2rs::c_unsetenv(a0)
}

fn f39(a0: Ptr<i8>) -> i32 {
    libcc2rs::c_system(a0)
}

fn f40(a0: Ptr<i8>) -> i32 {
    libcc2rs::c_mkstemp(a0)
}

fn f41(a0: FnPtr<fn()>) -> i32 {
    libcc2rs::c_atexit(a0)
}

fn f46(a0: Ptr<i8>) -> Ptr<i8> {
    use ::std::os::unix::ffi::OsStrExt;
    match a0.with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name))) {
        Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
        None => Ptr::null(),
    }
}

fn f45(a0: AnyPtr, a1: usize, a2: usize) -> AnyPtr {
    match a1.checked_mul(a2) {
        Some(__size) => libcc2rs::c_realloc(a0, __size),
        None => {
            libcc2rs::cpp2rust_errno().write(::libc::ENOMEM);
            AnyPtr::default()
        }
    }
}

fn f47(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_mkdtemp(a0)
}

fn f48(a0: f64, a1: i32, a2: Ptr<i32>, a3: Ptr<i32>) -> Ptr<i8> {
    libcc2rs::c_ecvt(a0, a1, a2, a3)
}

fn f49(a0: f64, a1: i32, a2: Ptr<i32>, a3: Ptr<i32>) -> Ptr<i8> {
    libcc2rs::c_fcvt(a0, a1, a2, a3)
}

fn f50(a0: f64, a1: i32, a2: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_gcvt(a0, a1, a2)
}

fn f51(a0: Ptr<i8>) -> i32 {
    libcc2rs::c_putenv(a0)
}

fn f52(a0: Ptr<Ptr<i8>>, a1: Ptr<Ptr<i8>>, a2: Ptr<Ptr<i8>>) -> i32 {
    libcc2rs::c_getsubopt(a0, a1, a2)
}

fn f54(a0: FnPtr<fn()>) -> i32 {
    libcc2rs::c_at_quick_exit(a0)
}

fn f55(a0: u32, a1: Ptr<i8>, a2: usize) -> Ptr<i8> {
    libcc2rs::c_initstate(a0, a1, a2)
}

fn f56(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_setstate(a0)
}

#[cfg(target_os = "linux")]
fn f57(a0: FnPtr<fn(i32, AnyPtr)>, a1: AnyPtr) -> i32 {
    libcc2rs::c_on_exit(a0, a1)
}

#[cfg(target_os = "linux")]
fn f58(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> i64 {
    libcc2rs::c_strtol(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f59(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> u64 {
    libcc2rs::c_strtoul(a0, a1, a2)
}

fn f60(a0: Ptr<u16>) -> Ptr<u16> {
    libcc2rs::c_seed48(a0)
}

#[cfg(target_os = "linux")]
fn f61(a0: usize, a1: usize) -> AnyPtr {
    libcc2rs::c_aligned_alloc(a0.next_power_of_two(), a1)
}

#[cfg(target_os = "linux")]
fn f62(a0: usize) -> AnyPtr {
    libcc2rs::c_aligned_alloc(4096, a0)
}

#[cfg(target_os = "linux")]
fn f63(a0: usize) -> AnyPtr {
    libcc2rs::c_aligned_alloc(4096, a0.next_multiple_of(4096))
}

#[cfg(target_os = "linux")]
fn f64(a0: AnyPtr) -> usize {
    if a0.is_null() {
        0
    } else {
        a0.reinterpret_cast::<u8>().len()
    }
}
