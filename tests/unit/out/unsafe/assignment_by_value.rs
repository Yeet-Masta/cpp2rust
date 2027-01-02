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
#[derive(CppRecord)]
pub struct H_long_ {
    pub p: *mut i64,
}
impl H_long_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i64) {
        (&raw mut (*this).p).write(p);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<H_long_>) {
        let o = o.as_ptr() as *mut H_long_;
        (&raw mut (*this).p).write({
            temporary!(__tmp_0: *mut ::libc::c_void = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = std::ptr::null_mut());
                exchange_0(LvalueRef::bind(&mut (*o).p), RvalueRef::bind(&mut __tmp_0))
            }
        });
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<H_long_>,
    ) -> LvalueRef<H_long_> {
        let o = o.as_ptr() as *mut H_long_;
        let this = this.as_ptr() as *mut H_long_;
        swap((&mut (*this).p).bind_lvalue(), (&mut (*o).p).bind_lvalue());
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for H_long_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut H_long_;
        if !((*this).p).is_null() {
            libc::printf(c"~%d ".as_ptr() as *const libc::c_char, (*(*this).p) as i32);
            {
                let __p = (*this).p;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl MoveAssignable for H_long_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            H_long_::constructor_3(RvalueRef::bind(src.as_ptr() as *mut H_long_))
        );
        H_long_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct H_int_ {
    pub p: *mut i32,
}
impl H_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).p).write(p);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<H_int_>) {
        let o = o.as_ptr() as *mut H_int_;
        (&raw mut (*this).p).write({
            temporary!(__tmp_1: *mut ::libc::c_void = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_1 = std::ptr::null_mut());
                exchange_1(LvalueRef::bind(&mut (*o).p), RvalueRef::bind(&mut __tmp_1))
            }
        });
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<H_int_>,
    ) -> LvalueRef<H_int_> {
        let o = o.as_ptr() as *mut H_int_;
        let this = this.as_ptr() as *mut H_int_;
        swap((&mut (*this).p).bind_lvalue(), (&mut (*o).p).bind_lvalue());
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for H_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut H_int_;
        if !((*this).p).is_null() {
            libc::printf(c"~%d ".as_ptr() as *const libc::c_char, (*(*this).p) as i32);
            {
                let __p = (*this).p;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl MoveAssignable for H_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            H_int_::constructor_3(RvalueRef::bind(src.as_ptr() as *mut H_int_))
        );
        H_int_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct C {
    pub p: *mut i32,
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).p).write(Box::leak(Box::new(v)) as *mut i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<C>>) {
        let o = o.as_ptr() as *const C;
        (&raw mut (*this).p).write(Box::leak(Box::new((*(*o).p) + (100))) as *mut i32);
    }
    pub unsafe fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<C>) -> LvalueRef<C> {
        let o = o.as_ptr() as *mut C;
        let this = this.as_ptr() as *mut C;
        swap((&mut (*this).p).bind_lvalue(), (&mut (*o).p).bind_lvalue());
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for C {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut C;
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, *(*this).p);
        {
            let __p = (*this).p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable for C {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            C::constructor_2(LvalueRef::bind(src.as_ptr() as *const C))
        );
        C::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for C {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            C::constructor_2(LvalueRef::bind(src.as_ptr() as *mut C))
        );
        C::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Holder {
    pub h: H_long_,
    pub c: C,
}
impl Holder {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_ptr() as *mut Holder;
        H_long_::constructor_3(&raw mut (*this).h, RvalueRef::bind(&mut (*_a0).h));
        C::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
    }
}
pub unsafe fn make_2(__return: *mut H_long_, mut v: i64) {
    H_long_::constructor_1(__return, Box::leak(Box::new(v)) as *mut i64);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, H_int_::constructor_1(Box::leak(Box::new(1)) as *mut i32));
    object!(b, H_int_::constructor_1(Box::leak(Box::new(2)) as *mut i32));
    {
        temporary!(__tmp_2: H_int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_2,
                H_int_::constructor_3(&raw mut __tmp_2, RvalueRef::bind(&mut b))
            );
            H_int_::copy_assign(
                LvalueRef::bind(&raw mut a),
                ParameterObject::bind(&mut __tmp_2),
            )
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *a.p,
        ((b.p).is_null()) as i32,
    );
    {
        temporary!(__tmp_3: H_int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_3,
                H_int_::constructor_1(&raw mut __tmp_3, Box::leak(Box::new(3)) as *mut i32)
            );
            H_int_::copy_assign(
                LvalueRef::bind(&raw mut a),
                ParameterObject::bind(&mut __tmp_3),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *a.p);
    object!(x, Holder, |x| {
        make_2(&raw mut (*x).h, 5_i64);
        C::constructor_1(&raw mut (*x).c, 6);
    });
    object!(y, Holder, |y| {
        make_2(&raw mut (*y).h, 7_i64);
        C::constructor_1(&raw mut (*y).c, 8);
    });
    assign!(x = RvalueRef(y));
    libc::printf(
        c"%ld %d %d\n".as_ptr() as *const libc::c_char,
        *x.h.p,
        *x.c.p,
        ((y.h.p).is_null()) as i32,
    );
    object!(c, C::constructor_1(9));
    object!(d, C::constructor_1(10));
    {
        temporary!(__tmp_4: C = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_4,
                C::constructor_2(&raw mut __tmp_4, LvalueRef::bind(&d))
            );
            C::copy_assign(
                LvalueRef::bind(&raw mut c),
                ParameterObject::bind(&mut __tmp_4),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *c.p);
    {
        temporary!(__tmp_5: C = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_5,
                C::constructor_2(&raw mut __tmp_5, LvalueRef::bind(&d))
            );
            C::copy_assign(
                LvalueRef::bind(&raw mut c),
                ParameterObject::bind(&mut __tmp_5),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *c.p);
    {
        temporary!(__tmp_6: C = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6, C::constructor_1(&raw mut __tmp_6, 11));
            C::copy_assign(
                LvalueRef::bind(&raw mut c),
                ParameterObject::bind(&mut __tmp_6),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *c.p);
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Unused_int_ {
    pub t: i32,
}
impl Unused_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut t: i32) {
        (&raw mut (*this).t).write(t);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Unused_int_>) {
        let _a0 = _a0.as_ptr() as *mut Unused_int_;
        (&raw mut (*this).t).write((*_a0).t);
    }
    pub unsafe fn copy_assign(this: LvalueRef<Self>, mut o: Unused_int_) -> LvalueRef<Unused_int_> {
        let this = this.as_ptr() as *mut Unused_int_;
        swap((&mut (*this).t).bind_lvalue(), (&mut o.t).bind_lvalue());
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Unused_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        Unused_int_::copy_assign(this, {
            let mut __v: Unused_int_ = ZeroInitialization::zero_init();
            Unused_int_::constructor_3(
                &raw mut __v,
                RvalueRef::bind(src.as_ptr() as *mut Unused_int_),
            );
            __v
        });
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Un {
    pub a: Unused_int_,
}
impl Un {
    pub unsafe fn g(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Un;
        return (*this).a.t;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Un>) {
        let _a0 = _a0.as_ptr() as *mut Un;
        Unused_int_::constructor_3(&raw mut (*this).a, RvalueRef::bind(&mut (*_a0).a));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Unused_int_::constructor_1(&raw mut (*this).a, 3);
    }
}
pub static mut un_3: std::cell::LazyCell<Un> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Un = ZeroInitialization::zero_init();
        Un::constructor_1(&raw mut __v);
        __v
    }
});
pub unsafe fn exchange_0(
    object: LvalueRef<*mut i64>,
    value: RvalueRef<*mut ::libc::c_void>,
) -> *mut i64 {
    let object = object.as_ptr() as *mut *mut i64;
    let value = value.as_ptr() as *mut *mut ::libc::c_void;
    let mut old: *mut i64 = *object;
    (*object) = std::ptr::null_mut();
    return old;
}
pub unsafe fn exchange_1(
    object: LvalueRef<*mut i32>,
    value: RvalueRef<*mut ::libc::c_void>,
) -> *mut i32 {
    let object = object.as_ptr() as *mut *mut i32;
    let value = value.as_ptr() as *mut *mut ::libc::c_void;
    let mut old: *mut i32 = *object;
    (*object) = std::ptr::null_mut();
    return old;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const un_3);
}
