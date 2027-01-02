#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut evals_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Str {
    pub s: Vec<libc::c_char>,
}
impl Str {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *const libc::c_char) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts(p, (0..).take_while(|&i| *(p).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Str;
        return !(((*this).s).len() <= 1);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Str>) {
        let _a0 = _a0.as_ptr() as *mut Str;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
    }
}
pub unsafe fn get_2(__return: *mut Str, mut p: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut evals_0)).prefix_inc();
    Str::constructor_1(__return, p);
    return;
}
pub unsafe fn ref_3(s: LvalueRef<Str>) -> LvalueRef<Str> {
    let s = s.as_ptr() as *mut Str;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut evals_0)).prefix_inc();
    return LvalueRef::bind(s);
}
pub unsafe fn env_4(mut d: *const libc::c_char) -> *const libc::c_char {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut evals_0)).prefix_inc();
    return if (*d) != 0 { d } else { std::ptr::null() };
}
pub unsafe fn num_5(mut n: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut evals_0)).prefix_inc();
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Str::constructor_1(c"a".as_ptr()));
    object!(e, Str::constructor_1(c"".as_ptr()));
    let mut r: Str = {
        temporary!(__tmp_1: Str = ZeroInitialization::zero_init());
        {
            let __tmp_0 = temporary!(__tmp_1, get_2(&raw mut __tmp_1, c"x".as_ptr(),)) as *mut Str;
            if Str::to_bool(LvalueRef::bind(&raw const (*__tmp_0))) {
                {
                    let mut __v: Str = ZeroInitialization::zero_init();
                    Str::constructor_4(&raw mut __v, RvalueRef::bind(&mut (*__tmp_0)));
                    __v
                }
            } else {
                {
                    let mut __v: Str = ZeroInitialization::zero_init();
                    get_2(&raw mut __v, c"y".as_ptr());
                    __v
                }
            }
        }
    };
    let _dtor_r = DestroyGuard::new(&raw mut r);
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        (r.s).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut evals_0),
    );
    {
        temporary!(__tmp_4: Str = ZeroInitialization::zero_init());
        temporary!(__tmp_2: Str = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_2 = {
                    let __tmp_3 =
                        temporary!(__tmp_4, get_2(&raw mut __tmp_4, c"".as_ptr(),)) as *mut Str;
                    if Str::to_bool(LvalueRef::bind(&raw const (*__tmp_3))) {
                        {
                            let mut __v: Str = ZeroInitialization::zero_init();
                            Str::constructor_4(&raw mut __v, RvalueRef::bind(&mut (*__tmp_3)));
                            __v
                        }
                    } else {
                        {
                            let mut __v: Str = ZeroInitialization::zero_init();
                            get_2(&raw mut __v, c"y".as_ptr());
                            __v
                        }
                    }
                }
            );
            assign!(r = RvalueRef(__tmp_2))
        }
    };
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        (r.s).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut evals_0),
    );
    let l: *mut Str = &mut (*({
        let __tmp_5 = ((ref_3(LvalueRef::bind(&mut e))).as_ptr() as *mut Str) as *mut Str;
        if Str::to_bool(LvalueRef::bind(&raw const (*__tmp_5))) {
            &mut (*__tmp_5) as *mut Str
        } else {
            (ref_3(LvalueRef::bind(&mut a))).as_ptr() as *mut Str
        }
    }));
    {
        let __s = ::std::slice::from_raw_parts(c"!".as_ptr(), libc::strlen(c"!".as_ptr())).to_vec();
        ((*l).s).append_chars(&__s);
    };
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        (a.s).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut evals_0),
    );
    match (&mut (*({
        let __tmp_7 = ((ref_3(LvalueRef::bind(&mut a))).as_ptr() as *mut Str) as *mut Str;
        if Str::to_bool(LvalueRef::bind(&raw const (*__tmp_7))) {
            &mut (*__tmp_7) as *mut Str
        } else {
            (ref_3(LvalueRef::bind(&mut e))).as_ptr() as *mut Str
        }
    }))
    .s as *mut Vec<libc::c_char>,)
    {
        (__tmp_6,) => {
            let mut __s =
                ::std::slice::from_raw_parts(c"set".as_ptr(), libc::strlen(c"set".as_ptr()))
                    .to_vec();
            __s.push(0);
            (*__tmp_6) = __s;
        }
    };
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        (a.s).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut evals_0),
    );
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        {
            let __tmp_8 = env_4(c"home".as_ptr());
            if !(__tmp_8.clone()).is_null() {
                __tmp_8.clone()
            } else {
                c"none".as_ptr()
            }
        },
        {
            let __tmp_9 = env_4(c"".as_ptr());
            if !(__tmp_9.clone()).is_null() {
                __tmp_9.clone()
            } else {
                c"none".as_ptr()
            }
        },
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        {
            let __tmp_10 = num_5(0);
            if __tmp_10 != 0 { __tmp_10 } else { 5 }
        },
        {
            let __tmp_11 = num_5(3);
            if __tmp_11 != 0 { __tmp_11 } else { 5 }
        },
        *std::cell::LazyCell::force_mut(&mut *&raw mut evals_0),
    );
    temporary!(__tmp_12: Str = ZeroInitialization::zero_init());
    let c: *const Str = temporary!(
        __tmp_12 = {
            let __tmp_13 = ((ref_3(LvalueRef::bind(&mut e))).as_ptr() as *mut Str) as *mut Str;
            if Str::to_bool(LvalueRef::bind(&raw const (*__tmp_13))) {
                (*__tmp_13).clone()
            } else {
                {
                    let mut __v: Str = ZeroInitialization::zero_init();
                    get_2(&raw mut __v, c"temp".as_ptr());
                    __v
                }
            }
        }
    );
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((*c).s).as_ptr());
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    let mut p: *mut i32 = std::ptr::null_mut();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(if !(p).is_null() {
            p
        } else {
            &mut (*(v).element(1_usize)) as *mut i32
        }),
    );
    0
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const evals_0);
}
