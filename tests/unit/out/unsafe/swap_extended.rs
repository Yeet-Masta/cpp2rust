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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
pub unsafe fn identity_1(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn swap_by_ptr_2(mut a: *mut i32, mut b: *mut i32) {
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub unsafe fn swap_by_ref_3(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = (a.as_ptr() as *mut i32);
    let b = (b.as_ptr() as *mut i32);
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 0;
    {
        {
            (*libcc2rs::cout_unsafe()).put((x));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut a: i32 = 1;
    let mut b: i32 = identity_1(a);
    {
        {
            (*libcc2rs::cout_unsafe()).put((b));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut c: i32 = 2;
    let mut p: *mut i32 = (&mut c as *mut i32);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*p));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut d: i32 = 3;
    let mut e: i32 = 4;
    swap_by_ptr_2((&mut d as *mut i32), (&mut e as *mut i32));
    let mut f: i32 = 4;
    let mut g: i32 = 5;
    swap_by_ref_3(LvalueRef::bind(&mut f), LvalueRef::bind(&mut g));
    let mut h: *mut i32 = (Box::leak(Box::new(6)) as *mut i32);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*h));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __p = h;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut i: *mut i32 = Box::leak(Box::new([7, 8, 0_i32])).as_mut_ptr();
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((*i.offset((0) as isize)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((*i.offset((1) as isize)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __p = i;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    swap_by_ptr_2(
        (Box::leak(Box::new(7)) as *mut i32),
        (Box::leak(Box::new(8)) as *mut i32),
    );
    swap_by_ptr_2(
        (Box::leak(Box::new(7)) as *mut i32).offset((0) as isize),
        (Box::leak(Box::new(8)) as *mut i32).offset((0) as isize),
    );
    swap_by_ref_3(
        LvalueRef::bind(&mut (*(Box::leak(Box::new(9)) as *mut i32))),
        LvalueRef::bind(&mut (*(Box::leak(Box::new(10)) as *mut i32))),
    );
    swap_by_ref_3(
        LvalueRef::bind(&mut (*(Box::leak(Box::new(9)) as *mut i32).offset((0) as isize))),
        LvalueRef::bind(&mut (*(Box::leak(Box::new(10)) as *mut i32).offset((0) as isize))),
    );
    object!(
        j,
        std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
            (Box::leak(Box::new(11)) as *mut i32)
        )
    );
    let mut k: *mut i32 =
        std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const j));
    {
        {
            (*libcc2rs::cout_unsafe()).put((*k));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(l, (std_unique_ptr_int__std_default_delete_int__), |l| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = 11);
            make_unique_0(l, RvalueRef::bind(&mut __tmp_0))
        })
    });
    let mut m: *mut i32 =
        std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const l));
    {
        {
            (*libcc2rs::cout_unsafe()).put((*m));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    assert!(((c) == (2)));
    return 0;
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
