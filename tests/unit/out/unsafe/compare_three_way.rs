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
pub struct std_compare_three_way {
    __empty: u8,
}
impl std_compare_three_way {
    pub unsafe fn operator_call_1_int_int(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
        u_: RvalueRef<i32>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_compare_three_way);
        let t_ = (t_.as_ptr() as *mut i32);
        let u_ = (u_.as_ptr() as *mut i32);
        {
            return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*t_), &(*u_)));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<Vec<libc::c_char>>,
        u_: RvalueRef<Vec<libc::c_char>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_compare_three_way);
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
        let u_ = (u_.as_ptr() as *mut Vec<libc::c_char>);
        {
            return StrongOrdering::from((*t_).compare_chars((*u_).chars()));
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_2: std_compare_three_way = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std_compare_three_way = ZeroInitialization::zero_init());
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_1 = {
                    (libcc2rs::is_lt(
                        ({
                            temporary!(__tmp_3 = 1);
                            temporary!(__tmp_4 = 2);
                            std_compare_three_way::operator_call_1_int_int(
                                LvalueRef::bind(
                                    &(*(temporary!(__tmp_2 = <std_compare_three_way>::default()))),
                                ),
                                RvalueRef::bind(&mut __tmp_3),
                                RvalueRef::bind(&mut __tmp_4),
                            )
                        }),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_1));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_0,) => {
                    (( * __tmp_0 ) ).put((( libcc2rs::is_gt((( { temporary!(__tmp_6 = std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); temporary!(__tmp_7 = std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_compare_three_way :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = <std_compare_three_way >::default() ) ) ) ) , RvalueRef ::bind ( & mut __tmp_6 ) , RvalueRef ::bind ( & mut __tmp_7 ) , ) } ) )) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
