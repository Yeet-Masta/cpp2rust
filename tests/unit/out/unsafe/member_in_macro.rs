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
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
pub struct Q {
    pub p: (i32, i32),
}
impl Q {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Q);
        return ((*this).p).0;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).p).write(((7), (8)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct N_Bz_int_ {
    pub v: CxxVector<i32>,
}
impl N_Bz_int_ {
    pub unsafe fn low(this: LvalueRef<Const<Self>>, k: LvalueRef<Const<i32>>) -> usize {
        let this = (this.as_ptr() as *const N_Bz_int_);
        let k = (k.as_ptr() as *const i32);
        return (if ((*k) > (5)) { 1 } else { 2 } as usize);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<N_Bz_int_>) {
        let _a0 = (_a0.as_ptr() as *mut N_Bz_int_);
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(
            (&raw mut (*this).v),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2, 3]) as *const i32), 3)))
                    .bind_parameter_object(),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct N_Mz_int_ {
    pub __base: N_Bz_int_,
}
impl Upcast<N_Bz_int_> for N_Mz_int_ {
    unsafe fn upcast(__p: *mut N_Mz_int_) -> *mut N_Bz_int_ {
        (base_ptr!(__p, __base) as *mut N_Bz_int_)
    }
}
impl Downcast<N_Mz_int_> for N_Bz_int_ {
    unsafe fn downcast(__p: *mut N_Bz_int_) -> *mut N_Mz_int_ {
        (derived_ptr!(__p, N_Mz_int_, __base) as *mut N_Mz_int_)
    }
}
impl N_Mz_int_ {
    pub unsafe fn operator_index(
        this: LvalueRef<Self>,
        k: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut N_Mz_int_);
        let k = (k.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_1: (u64, bool) = ZeroInitialization::zero_init());
            &mut (*match ({
                (((*temporary!(
                    __tmp_1,
                    N_Mz_int_::tr_3_const_int_ref(
                        LvalueRef::bind(this),
                        &raw mut __tmp_1,
                        LvalueRef::bind(k),
                    )
                ))
                .0) as usize)
            },)
            {
                (mut __tmp_0,) => &mut *((*this).__base.v).element((__tmp_0)),
            })
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        N_Bz_int_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<N_Mz_int_>) {
        let _a0 = (_a0.as_ptr() as *mut N_Mz_int_);
        N_Bz_int_::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
    }
    unsafe fn tr_3_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (u64, bool),
        k: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut N_Mz_int_);
        let k = (k.as_ptr() as *const i32);
        let mut position: usize = N_Bz_int_::low(
            LvalueRef::bind(&raw const (*this).__base),
            LvalueRef::bind(k),
        );
        if ((position) < (2_usize)) {
            __return.write(((position as u64), (false)));
            return;
        }
        __return.write(((position as u64), (true)));
        return;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, N_Mz_int_::constructor_1());
    object!(q, Q::constructor_1());
    {
        {
            let mut __tmp_2 = { Q::f(LvalueRef::bind(&raw mut q)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_2));
        };
        {
            (*libcc2rs::cout_unsafe()).put(((q.p).0));
        }
    };
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_4 = {
                    (*(({
                        temporary!(__tmp_5 = 3);
                        N_Mz_int_::operator_index(
                            LvalueRef::bind(&raw mut m),
                            LvalueRef::bind(&mut __tmp_5),
                        )
                    })
                    .as_ptr() as *mut i32))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_4));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(
                        (*(({
                            temporary!(__tmp_6 = 9);
                            N_Mz_int_::operator_index(
                                LvalueRef::bind(&raw mut m),
                                LvalueRef::bind(&mut __tmp_6),
                            )
                        })
                        .as_ptr() as *mut i32)),
                    );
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
