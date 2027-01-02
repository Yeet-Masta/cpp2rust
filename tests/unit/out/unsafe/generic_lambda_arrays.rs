#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn g_0(mut n: i32) -> i32 {
    let m: i32 = (n) + (1);
    let mut a: Box<[i32]> = (0..(m as i64)).map(|_| 0_i32).collect::<Box<[i32]>>();
    {
        let mut __tmp_0 = { a.as_mut_ptr() as *mut ::libc::c_void };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(((m as i64) as usize).wrapping_mul(::std::mem::size_of::<i32>() as usize))
        {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    return ((((m as i64) as usize).wrapping_mul(::std::mem::size_of::<i32>() as usize))
        .wrapping_add(::std::mem::size_of::<i32>() as usize)) as i32;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 5;
    let mut b: Box<[libc::c_char]> = (0..(n as i64))
        .map(|_| (0 as libc::c_char))
        .collect::<Box<[libc::c_char]>>();
    {
        let mut __tmp_1 = { b.as_mut_ptr() as *mut ::libc::c_void };
        let byte_0 = (__tmp_1) as *mut u8;
        for offset in
            0..(((n as i64) as usize).wrapping_mul(::std::mem::size_of::<libc::c_char>() as usize))
        {
            *byte_0.offset(offset as isize) = (('x' as libc::c_char) as i32) as u8;
        }
        (__tmp_1)
    };
    libc::printf(
        c"%zu %c\n".as_ptr() as *const libc::c_char,
        ((n as i64) as usize).wrapping_mul(::std::mem::size_of::<libc::c_char>() as usize),
        b[(4) as usize] as i32,
    );
    let mut f: FnPtr<Generic> = lambda!(Generic, {}, |x: LvalueRef<Const<i32>>| {
        let x = x.as_ptr() as *const i32;
        let len: i32 = *x;
        let mut c: Box<[libc::c_char]> = (0..(len as i64))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>();
        {
            let mut __tmp_2 = { c.as_mut_ptr() as *mut ::libc::c_void };
            let byte_0 = (__tmp_2) as *mut u8;
            for offset in 0..(((len as i64) as usize)
                .wrapping_mul(::std::mem::size_of::<libc::c_char>() as usize))
            {
                *byte_0.offset(offset as isize) = (('y' as libc::c_char) as i32) as u8;
            }
            (__tmp_2)
        };
        libc::printf(
            c"%zu %c\n".as_ptr() as *const libc::c_char,
            ((len as i64) as usize).wrapping_mul(::std::mem::size_of::<libc::c_char>() as usize),
            c[((len) - (1)) as usize] as i32,
        );
    });
    {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_3 = 7);
            f.spec::<fn(LvalueRef<Const<i32>>)>(0)
                .call(LvalueRef::bind(&mut __tmp_3))
        }
    };
    let mut h: FnPtr<fn(i32)> = FnPtr::<fn(i32)>::new(|mut x: i32| unsafe {
        let mut c: Box<[i16]> = (0..(x as i64)).map(|_| 0_i16).collect::<Box<[i16]>>();
        {
            let mut __tmp_4 = { c.as_mut_ptr() as *mut ::libc::c_void };
            let byte_0 = (__tmp_4) as *mut u8;
            for offset in
                0..(((x as i64) as usize).wrapping_mul(::std::mem::size_of::<i16>() as usize))
            {
                *byte_0.offset(offset as isize) = (0) as u8;
            }
            (__tmp_4)
        };
        libc::printf(
            c"%zu %d\n".as_ptr() as *const libc::c_char,
            ((x as i64) as usize).wrapping_mul(::std::mem::size_of::<i16>() as usize),
            c[((x) - (1)) as usize] as i32,
        );
    });
    h.call(6);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, g_0(3));
    0
}
pub static mut global_1: std::cell::LazyCell<FnPtr<fn(i32)>> =
    std::cell::LazyCell::new(|| unsafe {
        FnPtr::<fn(i32)>::new(|mut x: i32| unsafe {
            let mut c: Box<[libc::c_char]> = (0..(x as i64))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>();
            {
                let mut __tmp_5 = { c.as_mut_ptr() as *mut ::libc::c_void };
                let byte_0 = (__tmp_5) as *mut u8;
                for offset in 0..(((x as i64) as usize)
                    .wrapping_mul(::std::mem::size_of::<libc::c_char>() as usize))
                {
                    *byte_0.offset(offset as isize) = (('z' as libc::c_char) as i32) as u8;
                }
                (__tmp_5)
            };
            libc::printf(
                c"%zu %c\n".as_ptr() as *const libc::c_char,
                ((x as i64) as usize).wrapping_mul(::std::mem::size_of::<libc::c_char>() as usize),
                c[((x) - (1)) as usize] as i32,
            );
        })
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Last {
    __empty: EmptyObject,
}
impl Destructible for Last {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Last;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)).call(9);
    }
}
pub static mut last_2: std::cell::LazyCell<Last> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Last = <Last>::default();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut last_2),
            ))
        });
        __static
    }
});
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_1);
    std::cell::LazyCell::force(&*&raw const last_2);
}
