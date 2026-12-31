#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut handled_0: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut handled_by_1: libcc2rs::LazyStatic<u64> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_u64 });
pub unsafe fn h_2(mut s: i32) {
    ::libcc2rs::volatile_store_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut handled_0)), s);
    (*libcc2rs::LazyStatic::get(&raw mut handled_by_1)) = libc::pthread_self();
}
pub unsafe fn sleeper_3(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    (*(arg as *mut u64)) = libc::pthread_self();
    'loop_: while !(::libcc2rs::volatile_load_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut handled_0)),
    ) != 0)
    {
        libc::usleep((500_u32));
    }
    return std::ptr::null_mut();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: u64 = 0_u64;
    let mut self_: u64 = 0_u64;
    libcc2rs::set_signal_handler_unsafe((10), (Some(h_2 as unsafe fn(i32))));
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(sleeper_3 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        ((&mut self_ as *mut u64) as *mut ::libc::c_void),
    );
    libc::usleep((2000_u32));
    pthread_kill_foreign(t, 10);
    libc::pthread_join((t), (std::ptr::null_mut()));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::LazyStatic::get(&raw mut handled_by_1)) == (t)) as i32),
        (((self_) == (t)) as i32),
    );
    return 0;
}
::libcc2rs::foreign_function_unsafe!(pthread_kill_foreign = pthread_kill(a0: u64 , a1: i32 , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut handled_0);
    libcc2rs::LazyStatic::get(&raw mut handled_by_1);
}
