// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#[cfg(target_os = "linux")]
unsafe fn f100(a0: ::libc::pthread_t, a1: i32, a2: *mut i32, a3: *mut i32) -> i32 {
    libcc2rs::schedule_thread(a0, a1 != 0, &mut *a2, &mut *a3)
}

#[cfg(target_os = "linux")]
unsafe fn f101(a0: ::libc::pthread_t, a1: i32, a2: usize, a3: *mut ::libc::c_void) -> i32 {
    let __set = ::std::slice::from_raw_parts_mut(a3.cast::<u8>(), a2);
    libcc2rs::bind_thread(a0, a1 != 0, __set)
}

#[cfg(target_os = "linux")]
unsafe fn f102(a0: *mut ::libc::pthread_attr_t, a1: i32, a2: *mut i32) -> i32 {
    let mut __param = ::std::mem::zeroed::<::libc::sched_param>();
    if a1 != 0 {
        __param.sched_priority = *a2;
        return libcc2rs::c_api::pthread_attr_setschedparam(a0, &__param);
    }
    let __result = libcc2rs::c_api::pthread_attr_getschedparam(a0, &mut __param);
    *a2 = __param.sched_priority;
    __result
}

#[cfg(target_os = "linux")]
unsafe fn f104(
    a0: *mut ::libc::pthread_attr_t,
    a1: i32,
    a2: usize,
    a3: *mut ::libc::c_void,
) -> i32 {
    libcc2rs::unsafe_attr::affinity(a0, a1 != 0, a2, a3)
}

#[cfg(target_os = "linux")]
unsafe fn f105(a0: *mut ::libc::pthread_attr_t, a1: i32, a2: i32, a3: *mut u64) -> i32 {
    libcc2rs::unsafe_attr::mask(a0, a1 != 0, a2 != 0, a3)
}

#[cfg(target_os = "linux")]
fn f106(a0: u64, a1: i32, a2: u64) -> i32 {
    libcc2rs::queue_thread_signal(a0, a1, a2)
}
