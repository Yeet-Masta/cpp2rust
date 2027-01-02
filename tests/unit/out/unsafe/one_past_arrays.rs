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
pub unsafe fn count_1(mut first: *const libc::c_char, mut last: *const libc::c_char) -> i32 {
    let mut n: i32 = 0;
    'loop_: while (first) != (last) {
        first.prefix_inc();
        n.prefix_inc();
    }
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let s: [libc::c_char; 9] = std::mem::transmute(*b"ffasdf88\0");
    let mut e: *const libc::c_char = (*((&s as *const [libc::c_char; 9]).offset((1) as isize)))
        .as_ptr()
        .offset(-((1) as isize));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((e as usize).wrapping_sub(s.as_ptr() as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
    );
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let _first: *const libc::c_char = s.as_ptr();
        let _last: *const libc::c_char = (*((&s as *const [libc::c_char; 9]).offset((1) as isize)))
            .as_ptr()
            .offset(-((1) as isize));
        count_1(_first, _last)
    });
    let mut a: [i32; 3] = [1, 2, 3];
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((((*((&mut a as *mut [i32; 3]).offset((1) as isize))).as_mut_ptr() as usize)
            .wrapping_sub(a.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32,
    );
    let mut last: *mut i32 = (*((&mut a as *mut [i32; 3]).offset((1) as isize))).as_mut_ptr();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *last.offset((-1_i32) as isize),
    );
    object!(t, Vec<libc::c_char>, |t| {
        temporary!(__tmp_0: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: *const libc::c_char = s.as_ptr();
            let _last: *const libc::c_char = (*((&s as *const [libc::c_char; 9])
                .offset((1) as isize)))
            .as_ptr()
            .offset(-((1) as isize));
            temporary!(__tmp_0 = CxxAllocator::zero_init());
            basic_string_construct_2(t, _first, _last, LvalueRef::bind(&mut __tmp_0))
        }
    });
    libc::puts((t).as_ptr());
    let mut m: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut row: *mut [i32; 3] = (&mut m[(0) as usize] as *mut [i32; 3]).offset((1) as isize);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*row)[(1) as usize],
        *((*((&mut m[(0) as usize] as *mut [i32; 3]).offset((1) as isize)))
            .as_mut_ptr()
            .offset((2) as isize)),
    );
    0
}
pub unsafe fn basic_string_construct_2(
    __return: *mut Vec<libc::c_char>,
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_1 = { *first };
                (string).pop();
                (string).push(__tmp_1);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
