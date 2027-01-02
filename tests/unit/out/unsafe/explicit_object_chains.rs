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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Counter {
    pub n: i32,
}
impl Counter {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn add_1_struct_Counter(mut self_: Counter, mut k: i32) -> Counter {
        self_.n += k;
        libc::printf(c"add %d\n".as_ptr() as *const libc::c_char, k);
        return self_;
    }
}
impl Default for Counter {
    fn default() -> Self {
        unsafe { Counter { n: 0 } }
    }
}
impl Any {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: FnPtr<fn(Any) -> i32>) {
        (&raw mut (*this).v).write(42);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Any {
    pub v: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Counter::add_1_struct_Counter(
            Counter::add_1_struct_Counter(
                Counter::add_1_struct_Counter(<Counter>::default(), 1),
                2,
            ),
            3,
        )
        .n,
    );
    let mut l: FnPtr<Generic> = lambda!(Generic, {}, |mut self_: FnPtr<Generic>,
                                                      mut k: i32|
     -> FnPtr<Generic> {
        libc::printf(c"l %d\n".as_ptr() as *const libc::c_char, k);
        return self_.move_from();
    });
    {
        temporary!(__tmp_3: FnPtr<Generic> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            let __tmp_0 = temporary!(
                __tmp_1 = {
                    let __tmp_2 = temporary!(
                        __tmp_3 = {
                            let _self_: FnPtr<Generic> = l.copy_from();
                            l.copy_from()
                                .spec::<fn(FnPtr<Generic>, i32) -> FnPtr<Generic>>(0)
                                .call(_self_, 1)
                        }
                    ) as *mut FnPtr<Generic>;
                    {
                        let _self_: FnPtr<Generic> = (*__tmp_2).copy_from();
                        (*__tmp_2)
                            .copy_from()
                            .spec::<fn(FnPtr<Generic>, i32) -> FnPtr<Generic>>(0)
                            .call(_self_, 42)
                    }
                }
            ) as *mut FnPtr<Generic>;
            {
                let _self_: FnPtr<Generic> = (*__tmp_0).copy_from();
                (*__tmp_0)
                    .copy_from()
                    .spec::<fn(FnPtr<Generic>, i32) -> FnPtr<Generic>>(0)
                    .call(_self_, 100)
            }
        }
    };
    let mut g: FnPtr<fn(Any) -> i32> = FnPtr::<fn(Any) -> i32>::new(|mut self_: Any| -> i32 {
        unsafe {
            return self_.v;
        }
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let _self_: Any = {
            let mut __v: Any = ZeroInitialization::zero_init();
            Any::constructor_1_1(&raw mut __v, g.copy_from());
            __v
        };
        g.copy_from().call(_self_)
    });
    let mut fact: FnPtr<Generic> = lambda!(Generic, {}, |self_: LvalueRef<FnPtr<Generic>>,
                                                         mut n: i32|
     -> i32 {
        let self_ = self_.as_ptr() as *mut FnPtr<Generic>;
        return if (n) < (2) {
            1
        } else {
            (n) * ({
                let _self_: *mut FnPtr<Generic> = self_;
                (*self_)
                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                    .call(LvalueRef::bind(_self_), (n) - (1))
            })
        };
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let _self_: *mut FnPtr<Generic> = &mut fact;
        fact.spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
            .call(LvalueRef::bind(_self_), 5)
    });
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
