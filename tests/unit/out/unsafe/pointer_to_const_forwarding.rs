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
pub struct F {
    __empty: EmptyObject,
}
impl F {
    pub unsafe fn operator_call_1(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<*const i32>>,
    ) -> i32 {
        let this = this.as_ptr() as *const F;
        let p = p.as_ptr() as *const *const i32;
        return *(*p);
    }
    pub unsafe fn operator_call_2(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<*const i32>>,
        mut k: i32,
    ) -> i32 {
        let this = this.as_ptr() as *const F;
        let p = p.as_ptr() as *const *const i32;
        return (*(*p)) + (k);
    }
}
pub unsafe fn fwd_0(ds: RvalueRef<*const i32>) -> i32 {
    let ds = ds.as_ptr() as *mut *const i32;
    return {
        temporary!(__tmp_0: F = ZeroInitialization::zero_init());
        F::operator_call_1(
            LvalueRef::bind(&(*(temporary!(__tmp_0 = <F>::default())))),
            LvalueRef::bind(ds),
        )
    };
}
pub unsafe fn fwd_1(ds_0: RvalueRef<*const i32>, ds_1: RvalueRef<i32>) -> i32 {
    let ds_0 = ds_0.as_ptr() as *mut *const i32;
    let ds_1 = ds_1.as_ptr() as *mut i32;
    return {
        temporary!(__tmp_1: F = ZeroInitialization::zero_init());
        F::operator_call_2(
            LvalueRef::bind(&(*(temporary!(__tmp_1 = <F>::default())))),
            LvalueRef::bind(ds_0),
            *ds_1,
        )
    };
}
pub unsafe fn fwd_2(ds: RvalueRef<*mut i32>) -> i32 {
    let ds = ds.as_ptr() as *mut *mut i32;
    return {
        temporary!(__tmp_2: F = ZeroInitialization::zero_init());
        F::operator_call_1(
            LvalueRef::bind(&(*(temporary!(__tmp_2 = <F>::default())))),
            LvalueRef::bind(ds as *const *const i32),
        )
    };
}
pub unsafe fn fwd_3(ds: LvalueRef<*const i32>) -> i32 {
    let ds = ds.as_ptr() as *mut *const i32;
    return {
        temporary!(__tmp_3: F = ZeroInitialization::zero_init());
        F::operator_call_1(
            LvalueRef::bind(&(*(temporary!(__tmp_3 = <F>::default())))),
            LvalueRef::bind(ds),
        )
    };
}
pub unsafe fn fwd_4(ds: LvalueRef<*mut i32>) -> i32 {
    let ds = ds.as_ptr() as *mut *mut i32;
    return {
        temporary!(__tmp_4: F = ZeroInitialization::zero_init());
        F::operator_call_1(
            LvalueRef::bind(&(*(temporary!(__tmp_4 = <F>::default())))),
            LvalueRef::bind(ds as *const *const i32),
        )
    };
}
pub unsafe fn fwd_5(ds_0: LvalueRef<Const<*mut i32>>, ds_1: RvalueRef<i32>) -> i32 {
    let ds_0 = ds_0.as_ptr() as *const *mut i32;
    let ds_1 = ds_1.as_ptr() as *mut i32;
    return {
        temporary!(__tmp_5: F = ZeroInitialization::zero_init());
        F::operator_call_2(
            LvalueRef::bind(&(*(temporary!(__tmp_5 = <F>::default())))),
            LvalueRef::bind(ds_0 as *const *const i32),
            *ds_1,
        )
    };
}
pub unsafe fn get_6(p: LvalueRef<Const<*const i32>>) -> i32 {
    let p = p.as_ptr() as *const *const i32;
    return *(*p);
}
pub unsafe fn fwd2_7(ds: RvalueRef<*const i32>) -> i32 {
    let ds = ds.as_ptr() as *mut *const i32;
    return get_6(LvalueRef::bind(ds));
}
pub unsafe fn fwd2_8(ds: LvalueRef<*const i32>) -> i32 {
    let ds = ds.as_ptr() as *mut *const i32;
    return get_6(LvalueRef::bind(ds));
}
pub unsafe fn fwd2_9(ds: LvalueRef<*mut i32>) -> i32 {
    let ds = ds.as_ptr() as *mut *mut i32;
    return get_6(LvalueRef::bind(ds as *const *const i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Off_int__int_ {
    pub o: i32,
}
impl Off_int__int_ {
    pub unsafe fn impl_(
        this: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<*const i32>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const Off_int__int_;
        let b = b.as_ptr() as *const *const i32;
        return LvalueRef::bind(&(*(*b).offset(((*this).o) as isize)));
    }
    pub unsafe fn call_2_const_int_ptr(
        this: LvalueRef<Const<Self>>,
        ds: RvalueRef<*const i32>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const Off_int__int_;
        let ds = ds.as_ptr() as *mut *const i32;
        return LvalueRef::bind(
            (Off_int__int_::impl_(LvalueRef::bind(this), LvalueRef::bind(ds))).as_ptr()
                as *const i32,
        );
    }
    pub unsafe fn call_2_const_int_ptrref(
        this: LvalueRef<Const<Self>>,
        ds: LvalueRef<*const i32>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const Off_int__int_;
        let ds = ds.as_ptr() as *mut *const i32;
        return LvalueRef::bind(
            (Off_int__int_::impl_(LvalueRef::bind(this), LvalueRef::bind(ds))).as_ptr()
                as *const i32,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct S {
    pub v: [i32; 3],
}
impl S {
    pub unsafe fn at(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Off_int__int_>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const S;
        let o = o.as_ptr() as *const Off_int__int_;
        let mut p: *const i32 = (*this).v.as_ptr();
        return LvalueRef::bind(
            if {
                temporary!(__tmp_6: *const i32 = ZeroInitialization::zero_init());
                (*(({
                    temporary!(__tmp_6 = (*this).v.as_ptr());
                    Off_int__int_::call_2_const_int_ptr(
                        LvalueRef::bind(&raw const (*o)),
                        RvalueRef::bind(&mut __tmp_6),
                    )
                })
                .as_ptr() as *const i32))
                    < (0)
            } {
                &(*p) as *const i32
            } else {
                (Off_int__int_::call_2_const_int_ptrref(
                    LvalueRef::bind(&raw const (*o)),
                    LvalueRef::bind(&mut p),
                ))
                .as_ptr() as *const i32
            },
        );
    }
    pub unsafe fn thru(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const S;
        temporary!(__tmp_7: *const S = ZeroInitialization::zero_init());
        let s: *const *const S = temporary!(__tmp_7 = this);
        return {
            temporary!(__tmp_8: *const i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_9: *const i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_8 = &(*(*s)).v[(1) as usize] as *const i32);
                fwd_0(RvalueRef::bind(&mut __tmp_8))
            }) + ({
                temporary!(__tmp_9 = &(*(*s)).v[(2) as usize] as *const i32);
                temporary!(__tmp_10 = 10);
                fwd_1(
                    RvalueRef::bind(&mut __tmp_9),
                    RvalueRef::bind(&mut __tmp_10),
                )
            })
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe { S { v: [4, 5, 6] } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 1;
    let b: i32 = 2;
    let mut p: *const i32 = &b as *const i32;
    let mut q: *mut i32 = &mut a as *mut i32;
    let r: *mut i32 = &mut a as *mut i32;
    {
        temporary!(__tmp_11: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_11 = &mut a as *mut i32);
                fwd_2(RvalueRef::bind(&mut __tmp_11))
            },
            fwd_3(LvalueRef::bind(&mut p)),
            fwd_4(LvalueRef::bind(&mut q)),
            {
                temporary!(__tmp_12 = 3);
                fwd_5(LvalueRef::bind(&r), RvalueRef::bind(&mut __tmp_12))
            },
        )
    };
    {
        temporary!(__tmp_13: *const i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_13 = &b as *const i32);
                fwd2_7(RvalueRef::bind(&mut __tmp_13))
            },
            fwd2_8(LvalueRef::bind(&mut p)),
            fwd2_9(LvalueRef::bind(&mut q)),
        )
    };
    let mut s: S = <S>::default();
    {
        temporary!(__tmp_14: Off_int__int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            *(({
                temporary!(__tmp_14 = Off_int__int_ { o: 2 });
                S::at(
                    LvalueRef::bind(&raw const s),
                    LvalueRef::bind(&mut __tmp_14),
                )
            })
            .as_ptr() as *const i32),
            S::thru(LvalueRef::bind(&raw const s)),
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
