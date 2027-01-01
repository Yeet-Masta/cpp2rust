#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Arr_const_char_ {
    pub p: *const libc::c_char,
    pub n: u32,
}
impl Arr_const_char_ {
    pub unsafe fn cmp(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Arr_const_char_>>) -> i32 {
        let this = this.as_ptr() as *const Arr_const_char_;
        let o = o.as_ptr() as *const Arr_const_char_;
        return ((*this).n as i32) - ((*o).n as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Arr_int_ {
    pub p: *mut i32,
    pub n: u32,
}
impl Arr_int_ {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Arr_int_>>) -> bool {
        let this = this.as_ptr() as *const Arr_int_;
        let o = o.as_ptr() as *const Arr_int_;
        if ((*this).n) != ((*o).n) {
            return false;
        }
        {
            let mut i: u32 = 0_u32;
            'loop_: while (i) < ((*this).n) {
                'for_body: {
                    if !((*(*this).p.offset((i) as isize)) == (*(*o).p.offset((i) as isize))) {
                        return false;
                    }
                }
                i.postfix_inc();
            }
        }
        return true;
    }
    pub unsafe fn kind(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Arr_int_;
        return 0;
    }
}
impl Arr_const_char_ {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Arr_const_char_>>,
    ) -> bool {
        let this = this.as_ptr() as *const Arr_const_char_;
        let o = o.as_ptr() as *const Arr_const_char_;
        return (((*this).n) == ((*o).n))
            && (!({
                let mut __tmp_0 = { (*this).n as usize };
                let sa = core::slice::from_raw_parts(
                    ((*this).p as *const ::libc::c_void) as *const u8,
                    __tmp_0,
                );
                let sb = core::slice::from_raw_parts(
                    ((*o).p as *const ::libc::c_void) as *const u8,
                    __tmp_0,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            } != 0));
    }
}
impl Arr_const_char_ {
    pub unsafe fn kind(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Arr_const_char_;
        return 1;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Arr_const_char_ = Arr_const_char_ {
        p: c"abc".as_ptr(),
        n: 3_u32,
    };
    let mut b: Arr_const_char_ = Arr_const_char_ {
        p: c"abd".as_ptr(),
        n: 3_u32,
    };
    let mut x: [i32; 2] = [1, 2];
    let mut y: [i32; 2] = [1, 2];
    let mut c: Arr_int_ = Arr_int_ {
        p: x.as_mut_ptr(),
        n: 2_u32,
    };
    let mut d: Arr_int_ = Arr_int_ {
        p: y.as_mut_ptr(),
        n: 2_u32,
    };
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _o: *const Arr_const_char_ = &a;
            Arr_const_char_::operator_eq(LvalueRef::bind(&raw const a), LvalueRef::bind(_o))
        }) as i32,
        Arr_const_char_::operator_eq(LvalueRef::bind(&raw const a), LvalueRef::bind(&b)) as i32,
        Arr_int_::operator_eq(LvalueRef::bind(&raw const c), LvalueRef::bind(&d)) as i32,
        Arr_const_char_::kind(LvalueRef::bind(&raw const a)),
        Arr_int_::kind(LvalueRef::bind(&raw const c)),
        Arr_const_char_::cmp(LvalueRef::bind(&raw const a), LvalueRef::bind(&b)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
