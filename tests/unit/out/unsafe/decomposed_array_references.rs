#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut arr_0: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3, 4] });
pub unsafe fn get_1() -> *mut [i32; 4] {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_0));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct H {
    pub v: [i32; 3],
}
impl H {
    pub unsafe fn ref_(this: LvalueRef<Self>) -> *mut [i32; 3] {
        let this = this.as_ptr() as *mut H;
        return &mut (*this).v;
    }
    pub unsafe fn cref(this: LvalueRef<Const<Self>>) -> *const [i32; 3] {
        let this = this.as_ptr() as *const H;
        return &(*this).v;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for H {
    fn default() -> Self {
        unsafe { H { v: [7, 8, 9] } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut __decomp_2: [i32; 4] = {
        let __tmp_0 = get_1();
        std::array::from_fn::<_, 4, _>(|__i: usize| (*__tmp_0)[__i])
    };
    __decomp_2[(0) as usize] = 9;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        __decomp_2[(0) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_0))[(0) as usize],
        __decomp_2[(3) as usize],
    );
    let mut h: H = <H>::default();
    let mut __decomp_3: [i32; 3] = {
        let __tmp_1 = H::ref_(LvalueRef::bind(&raw mut h));
        std::array::from_fn::<_, 3, _>(|__i: usize| (*__tmp_1)[__i])
    };
    __decomp_3[(0) as usize] = 1;
    let __decomp_4: [i32; 3] = {
        let __tmp_2 = H::cref(LvalueRef::bind(&raw const h));
        std::array::from_fn::<_, 3, _>(|__i: usize| (*__tmp_2)[__i])
    };
    let __decomp_5: *mut [i32; 3] = H::ref_(LvalueRef::bind(&raw mut h));
    (*__decomp_5)[(0) as usize] = 5;
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        h.v[(0) as usize],
        __decomp_4[(0) as usize],
        __decomp_3[(2) as usize],
        (*__decomp_5)[(2) as usize],
    );
    let mut __decomp_6: [i32; 3] = {
        temporary!(__tmp_4: H = ZeroInitialization::zero_init());
        {
            let __tmp_3 = H::ref_(LvalueRef::bind(
                &mut (*(temporary!(__tmp_4 = <H>::default()))),
            ));
            std::array::from_fn::<_, 3, _>(|__i: usize| (*__tmp_3)[__i])
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((__decomp_6[(0) as usize]) + (__decomp_6[(1) as usize])) + (__decomp_6[(2) as usize]),
    );
    let mut __decomp_7: [i32; 2] = {
        let __tmp_5 = &mut (*FnPtr::<fn() -> *mut [i32; 2]>::new(|| -> *mut [i32; 2] {
            unsafe {
                return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut k_8));
            }
        })
        .call());
        std::array::from_fn::<_, 2, _>(|__i: usize| (*__tmp_5)[__i])
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        __decomp_7[(0) as usize],
        __decomp_7[(1) as usize],
    );
    let mut w: *mut [i32; 4] = get_1();
    (*w)[(1) as usize] = 20;
    let mut e: i32 = *(*get_1()).as_mut_ptr();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_0))[(1) as usize],
        e,
    );
    0
}
static mut k_8: std::cell::LazyCell<[i32; 2]> = std::cell::LazyCell::new(|| unsafe { [3, 4] });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const arr_0);
}
