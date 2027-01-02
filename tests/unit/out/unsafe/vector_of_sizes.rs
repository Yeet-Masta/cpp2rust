#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<u64>, |v| Constructor::construct(
        v,
        (3_usize, (&mut (5_u64)).bind_lvalue_const())
    ));
    let mut n: usize = 2_usize;
    object!(w, CxxVector<u64>, |w| Constructor::construct(
        w,
        (
            n,
            ((&mut n as *const usize).cast::<u64>()).bind_lvalue_const()
        )
    ));
    object!(x, CxxVector<u64>, |x| Constructor::construct(x, (n,)));
    {
        temporary!(__tmp_0: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut w).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    &raw mut __tmp_0,
                    ((&mut ((w).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            n,
            (&mut (n as u64)).bind_lvalue_const(),
        )
    };
    CxxVector::assign_fill(
        (&mut w).bind_lvalue(),
        n,
        (&mut ((n).wrapping_add(1_usize) as u64)).bind_lvalue_const(),
    );
    object!(y, CxxVector<i32>, |y| Constructor::construct(
        y,
        (3_usize, (&mut (5)).bind_lvalue_const())
    ));
    libc::printf(
        c"%zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        (v).size(),
        (w).size(),
        *(w).element(0_usize),
        ((x).size()).wrapping_add((y).size()),
    );
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
