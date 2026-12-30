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
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct K {
    pub p: *mut i32,
}
impl K {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).p).write((Box::leak(Box::new(v)) as *mut i32));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<K>>) {
        let o = (o.as_ptr() as *const K);
        (&raw mut (*this).p).write((Box::leak(Box::new((*(*o).p))) as *mut i32));
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<K>) {
        let o = (o.as_ptr() as *mut K);
        (&raw mut (*this).p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<K>>) -> bool {
        let this = (this.as_ptr() as *const K);
        let o = (o.as_ptr() as *const K);
        return ((*(*this).p) < (*(*o).p));
    }
}
impl CopyAssignable for K {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<K>>) -> LvalueRef<K> {
        let this = (this.as_ptr() as *mut K);
        let o = (o.as_ptr() as *const K);
        (*(*this).p) = (*(*o).p);
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for K {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut K);
        {
            let __p = (*this).p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for K {
    fn default() -> Self {
        unsafe {
            K {
                p: (Box::leak(Box::new(0)) as *mut i32),
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: Map<K, (K, i32)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    object!(a, K::constructor_2(1));
    (*(m).subscript((&a), || 0_i32)) = 4;
    {
        temporary!(__tmp_0: K = ZeroInitialization::zero_init());
        (*(m).subscript_move(
            (temporary!(__tmp_0, K::constructor_2(&raw mut __tmp_0, 2))),
            || 0_i32,
        )) = 5
    };
    let mut q: (K, i32) = (
        ({
            let mut __v: K = ZeroInitialization::zero_init();
            K::constructor_3(&raw mut __v, LvalueRef::bind(&a));
            __v
        }),
        (3),
    );
    let _dtor_q = DestroyGuard::new(&raw mut q);
    let mut r: (K, i32) = (
        ({
            let mut __v: K = ZeroInitialization::zero_init();
            K::constructor_3(&raw mut __v, LvalueRef::bind(&a));
            __v
        }),
        (3),
    );
    let _dtor_r = DestroyGuard::new(&raw mut r);
    {
        temporary!(__tmp_1: K = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
            (*(m).subscript((&a), || 0_i32)),
            (*(m).subscript_move(
                (temporary!(__tmp_1, K::constructor_2(&raw mut __tmp_1, 2))),
                || 0_i32,
            )),
            (*(q).0.p),
            (*(r).0.p),
        )
    };
    0
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for K {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for K {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        K::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for K {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        K::constructor_4(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
