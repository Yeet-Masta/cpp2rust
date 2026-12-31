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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Self_ {
    pub p: *mut Self_,
    pub v: i32,
}
impl Self_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Self_);
        return if ((((*this).p).cast_const()) == (this)) {
            (*this).v
        } else {
            -1_i32
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).p).write(this);
        (&raw mut (*this).v).write(3);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct CD {
    pub c: libc::c_char,
    pub d: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder {
    pub r: *const Self_,
}
static mut __tmp_0: libcc2rs::LazyStatic<Box<Self_>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Box<Self_> = Box::new(ZeroInitialization::zero_init());
        Self_::constructor_1(&raw mut *__v);
        __v
    }
});
pub static mut ext_0: libcc2rs::LazyStatic<*const Self_> =
    libcc2rs::LazyStatic::new(|| unsafe { &mut **libcc2rs::LazyStatic::get(&raw mut __tmp_0) });
static mut __tmp_1: libcc2rs::LazyStatic<Box<Self_>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Box<Self_> = Box::new(ZeroInitialization::zero_init());
        Self_::constructor_1(&raw mut *__v);
        __v
    }
});
pub static mut h_1: libcc2rs::LazyStatic<Holder> = libcc2rs::LazyStatic::new(|| unsafe {
    Holder {
        r: &mut **libcc2rs::LazyStatic::get(&raw mut __tmp_1),
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Loop {
    pub next: *mut Loop,
    pub v: i32,
}
pub static mut a_3: libcc2rs::LazyStatic<Loop> = libcc2rs::LazyStatic::new(|| unsafe {
    Loop {
        next: (&raw mut (*libcc2rs::LazyStatic::get(&raw mut b_2)) as *mut Loop),
        v: 1,
    }
});
pub static mut b_2: libcc2rs::LazyStatic<Loop> =
    libcc2rs::LazyStatic::new(|| unsafe { unsafe { <Loop>::zero_init() } });
unsafe fn __init_b_2() {
    {
        (&raw mut (*(&raw mut (*libcc2rs::LazyStatic::get(&raw mut b_2)))).next)
            .write((&raw mut (*libcc2rs::LazyStatic::get(&raw mut a_3)) as *mut Loop));
        (&raw mut (*(&raw mut (*libcc2rs::LazyStatic::get(&raw mut b_2)))).v).write(2);
    };
}
pub static mut self_4: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe {
    (((::std::mem::size_of::<i32>() as usize).wrapping_add(1_usize)) as i32)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct SI {
    pub me: *mut SI,
}
pub static mut si_5: libcc2rs::LazyStatic<SI> =
    libcc2rs::LazyStatic::new(|| unsafe { unsafe { <SI>::zero_init() } });
unsafe fn __init_si_5() {
    {
        (&raw mut (*(&raw mut (*libcc2rs::LazyStatic::get(&raw mut si_5)))).me)
            .write((&raw mut (*libcc2rs::LazyStatic::get(&raw mut si_5)) as *mut SI));
    };
}
pub static mut vp_6: libcc2rs::LazyStatic<*mut ::libc::c_void> =
    libcc2rs::LazyStatic::new(|| unsafe { unsafe { <*mut ::libc::c_void>::zero_init() } });
unsafe fn __init_vp_6() {
    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut vp_6))).write(
        ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut vp_6)) as *mut *mut ::libc::c_void)
            as *mut ::libc::c_void),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (Self_::get(LvalueRef::bind(
            &raw const (*(*libcc2rs::LazyStatic::get(&raw mut ext_0))),
        ))),
        (Self_::get(LvalueRef::bind(
            &raw const (*(*libcc2rs::LazyStatic::get(&raw mut h_1)).r),
        ))),
        ((*(*libcc2rs::LazyStatic::get(&raw mut a_3)).next).v),
        ((*(*libcc2rs::LazyStatic::get(&raw mut b_2)).next).v),
        (*libcc2rs::LazyStatic::get(&raw mut self_4)),
        ((((*libcc2rs::LazyStatic::get(&raw mut si_5)).me)
            == (&raw mut (*libcc2rs::LazyStatic::get(&raw mut si_5)) as *mut SI)) as i32),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((*libcc2rs::LazyStatic::get(&raw mut vp_6))
            == ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut vp_6)) as *mut *mut ::libc::c_void)
                as *mut ::libc::c_void)) as i32),
    );
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        (::std::mem::offset_of!(CD, d)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((((*libcc2rs::LazyStatic::get(&raw mut lsi_7)).me)
            == (&raw mut (*libcc2rs::LazyStatic::get(&raw mut lsi_7)) as *mut SI)) as i32),
    );
    return 0;
}
static mut lsi_7: libcc2rs::LazyStatic<SI> =
    libcc2rs::LazyStatic::new(|| unsafe { unsafe { <SI>::zero_init() } });
unsafe fn __init_lsi_7() {
    {
        (&raw mut (*(&raw mut (*libcc2rs::LazyStatic::get(&raw mut lsi_7)))).me)
            .write((&raw mut (*libcc2rs::LazyStatic::get(&raw mut lsi_7)) as *mut SI));
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    __init_b_2();
    __init_si_5();
    __init_vp_6();
    __init_lsi_7();
    libcc2rs::LazyStatic::get(&raw mut ext_0);
    libcc2rs::LazyStatic::get(&raw mut h_1);
    libcc2rs::LazyStatic::get(&raw mut a_3);
    libcc2rs::LazyStatic::get(&raw mut b_2);
    libcc2rs::LazyStatic::get(&raw mut self_4);
    libcc2rs::LazyStatic::get(&raw mut si_5);
    libcc2rs::LazyStatic::get(&raw mut vp_6);
}
