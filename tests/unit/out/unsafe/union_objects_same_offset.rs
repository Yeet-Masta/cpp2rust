#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(move_assign)]
pub struct N {
    pub n: Vec<libc::c_char>,
}
impl N {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*s), vec![0]));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<N>) {
        let o = o.as_ptr() as *mut N;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*o).n, vec![0]));
    }
}
impl Destructible for N {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut N;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union U {
    pub c: libc::c_char,
    pub v: ::std::mem::ManuallyDrop<N>,
    pub e: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl U {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(U {
            c: (0 as libc::c_char),
        });
    }
}
impl Destructible for U {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut U;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(u, U::constructor_1());
    construct_at_2(
        &mut (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()) as *mut Vec<libc::c_char>,
        &std::mem::transmute(*b"err\0"),
    );
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()).as_ptr(),
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        &raw mut (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()),
    ));
    libc::puts(c"1".as_ptr());
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: N = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_0,
                N::constructor_1(
                    &raw mut __tmp_0,
                    ParameterObject::bind(temporary!(
                        __tmp_1 = std::slice::from_raw_parts(
                            c"v".as_ptr(),
                            (0..).take_while(|&i| *(c"v".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    ))
                )
            );
            construct_at_3(
                &mut (*(&raw const u.v).cast_mut().cast::<N>()) as *mut N,
                RvalueRef::bind(&mut __tmp_0),
            )
        }
    };
    libc::puts(c"2".as_ptr());
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*(&raw const u.v).cast_mut().cast::<N>()).n).as_ptr(),
    );
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: N = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_2,
                N::constructor_1(
                    &raw mut __tmp_2,
                    ParameterObject::bind(temporary!(
                        __tmp_3 = std::slice::from_raw_parts(
                            c"w".as_ptr(),
                            (0..).take_while(|&i| *(c"w".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    ))
                )
            );
            assign!((*(&raw const u.v).cast_mut().cast::<N>()) = RvalueRef(__tmp_2))
        }
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*(&raw const u.v).cast_mut().cast::<N>()).n).as_ptr(),
    );
    <N as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*(&raw const u.v).cast_mut().cast::<N>()),
    ));
    construct_at_2(
        &mut (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()) as *mut Vec<libc::c_char>,
        &std::mem::transmute(*b"err\0"),
    );
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()).as_ptr(),
    );
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"uu".as_ptr(), libc::strlen(c"uu".as_ptr())).to_vec();
        __s.push(0);
        (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()) = __s;
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()).as_ptr(),
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        &raw mut (*(&raw const u.e).cast_mut().cast::<Vec<libc::c_char>>()),
    ));
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __p: *mut N = ((&mut (*(&raw const u.v).cast_mut().cast::<N>()) as *mut N)
                as *mut ::libc::c_void)
                .cast();
            N::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_4 = std::slice::from_raw_parts(
                        c"z".as_ptr(),
                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            );
            __p
        }
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*(&raw const u.v).cast_mut().cast::<N>()).n).as_ptr(),
    );
    object!(
        m,
        N::constructor_2(RvalueRef::bind(
            &mut (*(&raw const u.v).cast_mut().cast::<N>())
        ))
    );
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (m.n).as_ptr());
    0
}
pub unsafe fn raw_address_4(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_5(object: LvalueRef<N>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut N;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_2(
    mut location: *mut Vec<libc::c_char>,
    args: *const [libc::c_char; 4],
) -> *mut Vec<libc::c_char> {
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_4(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write({
                let mut __tmp_5 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_5,
                    (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_3(mut location: *mut N, args: RvalueRef<N>) -> *mut N {
    let args = args.as_ptr() as *mut N;
    {
        return {
            let __p: *mut N = (raw_address_5(LvalueRef::bind(&mut (*location)))).cast();
            N::constructor_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
