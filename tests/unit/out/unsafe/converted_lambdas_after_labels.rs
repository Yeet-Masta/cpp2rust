#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl fn_int__int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).tag).write((*f).call(1));
    }
}
impl fn_int__int__ {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).tag).write((*f).call(1));
    }
}
impl fn_int__int__ {
    pub unsafe fn constructor_2_3(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).tag).write((*f).call(1));
    }
}
impl fn_int__int__ {
    pub unsafe fn constructor_2_4(this: *mut Self, f: RvalueRef<Option<unsafe fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>;
        (&raw mut (*this).tag).write((*f).unwrap()(1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct fn_int__int__ {
    pub tag: i32,
}
impl fn_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for fn_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut fn_int__int__;
        if (*this).tag != 0 {
            libc::printf(c"~%d\n".as_ptr() as *const libc::c_char, (*this).tag);
        }
    }
}
impl Default for fn_int__int__ {
    fn default() -> Self {
        unsafe { fn_int__int__ { tag: 0 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut k: i32 = 0_i32;
    let mut f: fn_int__int__ = <fn_int__int__>::default();
    let mut _dtor_f = None;
    let mut g: fn_int__int__ = <fn_int__int__>::default();
    let mut _dtor_g = None;
    let mut h: fn_int__int__ = <fn_int__int__>::default();
    let mut _dtor_h = None;
    let mut i: fn_int__int__ = <fn_int__int__>::default();
    let mut _dtor_i = None;
    goto_block!({
        '__entry: {
            k = 5;
            f = {
                temporary!(__tmp_0: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
                {
                    let mut __v: fn_int__int__ = ZeroInitialization::zero_init();
                    fn_int__int__::constructor_2_1(
                        &raw mut __v,
                        RvalueRef::bind(temporary!(
                            __tmp_0 = lambda!(
                                {
                                    let k: *mut i32 = &mut k;
                                },
                                |mut x: i32| -> i32 {
                                    return (x) + (*k);
                                }
                            )
                        )),
                    );
                    __v
                }
            };
            _dtor_f = Some(DestroyGuard::new(&raw mut f));
            g = {
                temporary!(__tmp_1: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
                {
                    let mut __v: fn_int__int__ = ZeroInitialization::zero_init();
                    fn_int__int__::constructor_2_2(
                        &raw mut __v,
                        RvalueRef::bind(temporary!(
                            __tmp_1 = lambda!(
                                {
                                    let k: *mut i32 = &mut k;
                                },
                                |mut x: i32| -> i32 {
                                    return (x) - (*k);
                                }
                            )
                        )),
                    );
                    __v
                }
            };
            _dtor_g = Some(DestroyGuard::new(&raw mut g));
            h = {
                temporary!(__tmp_2: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
                {
                    let mut __v: fn_int__int__ = ZeroInitialization::zero_init();
                    fn_int__int__::constructor_2_3(
                        &raw mut __v,
                        RvalueRef::bind(temporary!(
                            __tmp_2 = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                                unsafe {
                                    return x;
                                }
                            })
                        )),
                    );
                    __v
                }
            };
            _dtor_h = Some(DestroyGuard::new(&raw mut h));
            i = {
                temporary!(__tmp_3: Option<unsafe fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
                {
                    let mut __v: fn_int__int__ = ZeroInitialization::zero_init();
                    fn_int__int__::constructor_2_4(
                        &raw mut __v,
                        RvalueRef::bind(temporary!(
                            __tmp_3 = Some(|mut x: i32| -> i32 {
                                unsafe {
                                    return (x) * (9);
                                }
                            })
                        )),
                    );
                    __v
                }
            };
            _dtor_i = Some(DestroyGuard::new(&raw mut i));
            libc::printf(
                c"%d %d %d\n".as_ptr() as *const libc::c_char,
                f.tag,
                g.tag,
                h.tag,
            );
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut n_0)).postfix_inc()) > (2) {
                return 0;
            }
            goto!('l);
        }
        'l: {
            libc::printf(c"l\n".as_ptr() as *const libc::c_char);
        }
    });
    0
}
static mut n_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn __cpp2rust_init_globals() {}
