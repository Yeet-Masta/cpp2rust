#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type lib_Mode = i32;
pub const lib_Mode_kFast: lib_Mode = 0;
pub const lib_Mode_kSlow: lib_Mode = 5;
pub type lib_Error = u32;
pub const lib_Error_kNone: lib_Error = 0;
pub const lib_Error_kBad: lib_Error = 1;
pub type lib_Parser_State = u32;
pub const lib_Parser_State_kStart: lib_Parser_State = 0;
pub const lib_Parser_State_kEnd: lib_Parser_State = 1;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct lib_Parser {
    pub state: lib_Parser_State,
}
impl lib_Parser {
    pub unsafe fn next(this: LvalueRef<Self>, mut mode: lib_Mode) -> lib_Mode {
        let this = (this.as_ptr() as *mut lib_Parser);
        (*this).state = lib_Parser_State_kEnd;
        return if ((mode) == (lib_Mode_kFast)) {
            lib_Mode_kSlow
        } else {
            lib_Mode_kFast
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for lib_Parser {
    fn default() -> Self {
        unsafe {
            lib_Parser {
                state: lib_Parser_State_kStart,
            }
        }
    }
}
pub unsafe fn message_0(mut error: lib_Error) -> *const libc::c_char {
    return if ((error as i32) == (lib_Error_kBad as i32)) {
        c"bad".as_ptr()
    } else {
        c"ok".as_ptr()
    };
}
pub unsafe fn counter_1() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut count_2)).prefix_inc());
}
pub unsafe fn twice_3(mut value: i32) -> i32 {
    return ((value) + (value));
}
static mut count_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn local_4() -> i32 {
    return 1;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut parser: lib_Parser = <lib_Parser>::default();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (lib_Parser::next(LvalueRef::bind(&raw mut parser), lib_Mode_kFast) as i32),
        (parser.state as i32),
    );
    libc::printf(
        c"%s %d %d\n".as_ptr() as *const libc::c_char,
        (message_0(lib_Error_kBad)),
        (counter_1()),
        (twice_3(4)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (other_5(lib_Error_kNone) as i32),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (counter_1()),
        (local_4()),
    );
    0
}
pub unsafe fn local_6() -> i32 {
    return 2;
}
pub unsafe fn other_5(mut error: lib_Error) -> lib_Mode {
    let mut parser: lib_Parser = <lib_Parser>::default();
    libc::printf(
        c"%s %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (message_0(error)),
        (counter_1()),
        (local_6()),
        (twice_3(5)),
        (parser.state as i32),
    );
    return lib_Parser::next(LvalueRef::bind(&raw mut parser), lib_Mode_kFast);
}
pub unsafe fn __cpp2rust_init_globals() {}
