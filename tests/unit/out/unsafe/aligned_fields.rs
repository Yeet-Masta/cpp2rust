#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Line {
    pub c: libc::c_char,
    __pad0: [u8; 15],
    pub v: i32,
    pub d: libc::c_char,
    __pad1: [u8; 3],
    pub e: libc::c_char,
}
#[repr(C, align(32))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Big {
    pub a: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Holder {
    pub c: libc::c_char,
    pub b: Big,
    pub r: *mut i32,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self, x: LvalueRef<i32>) {
        let x = (x.as_ptr() as *mut i32);
        (&raw mut (*this).c).write(('h' as libc::c_char));
        (&raw mut (*this).b).write(Big { a: 4 });
        (&raw mut (*this).r).write(x);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Base {
    pub c: libc::c_char,
}
impl Base {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base {
    fn default() -> Self {
        unsafe {
            Base {
                c: ('b' as libc::c_char),
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Der {
    pub __base: Base,
    __pad0: [u8; 7],
    pub k: i32,
}
impl Upcast<Base> for Der {
    unsafe fn upcast(__p: *mut Der) -> *mut Base {
        (base_ptr!(__p, __base) as *mut Base)
    }
}
impl Downcast<Der> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut Der {
        (derived_ptr!(__p, Der, __base) as *mut Der)
    }
}
impl Der {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Der {
    fn default() -> Self {
        unsafe {
            Der {
                __base: <Base>::default(),
                __pad0: [0u8; 7],
                k: 5,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Mix {
    pub s: i16,
    __bits0: [u8; 6],
    pub t: i16,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut l: Line = Line {
        c: ('a' as libc::c_char),
        __pad0: [0u8; 15],
        v: 1,
        d: ('b' as libc::c_char),
        __pad1: [0u8; 3],
        e: ('c' as libc::c_char),
    };
    libc::printf(
        c"%zu %zu %zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Line>()),
        (::std::mem::align_of::<Line>()),
        (::std::mem::offset_of!(Line, v)),
        (::std::mem::offset_of!(Line, d)),
        (::std::mem::offset_of!(Line, e)),
        (::std::mem::size_of::<Big>()),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((((&mut l.v as *mut i32) as usize).wrapping_rem(16_usize)) as i32),
        ((((&mut l.e as *mut libc::c_char) as usize)
            .wrapping_sub(((&mut l.d as *mut libc::c_char) as usize))) as i32),
    );
    let mut x: i32 = 3;
    object!(h, Holder::constructor_1(LvalueRef::bind(&mut x)));
    libc::printf(
        c"%zu %d %d %d\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Holder>()),
        (h.b.a),
        (*h.r),
        ((((&mut h.b as *mut Big) as usize).wrapping_rem(32_usize)) as i32),
    );
    let mut d: Der = <Der>::default();
    libc::printf(
        c"%zu %d %c\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Der>()),
        (d.k),
        (d.__base.c as i32),
    );
    let mut m: Mix = Mix {
        s: 1_i16,
        __bits0: [0u8; 6].with_bits::<u32>(16, 3, 2_u32),
        t: 3_i16,
    };
    match ({ 5_u32 }, &mut (m.__bits0)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1).set_bits::<u32>(16, 3, __tmp_0);
        }
    };
    libc::printf(
        c"%zu %d %d %d\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Mix>()),
        (m.s as i32),
        (m.__bits0.bits::<u32>(16, 3) as i32),
        (m.t as i32),
    );
    let mut n: *mut Line = (Box::leak(Box::new(Line {
        c: ('x' as libc::c_char),
        __pad0: [0u8; 15],
        v: 2,
        d: ('y' as libc::c_char),
        __pad1: [0u8; 3],
        e: ('z' as libc::c_char),
    })) as *mut Line);
    libc::printf(
        c"%c%d%c%c\n".as_ptr() as *const libc::c_char,
        ((*n).c as i32),
        ((*n).v),
        ((*n).d as i32),
        ((*n).e as i32),
    );
    {
        let __p = n;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
