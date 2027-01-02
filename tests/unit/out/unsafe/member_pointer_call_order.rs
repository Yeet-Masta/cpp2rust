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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub a: [i32; 2],
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).a).write([x, (x) + (1)]);
        libc::printf(c"+A ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut A;
        return (*this).a.as_mut_ptr();
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut A;
        return (*this).a.as_mut_ptr().offset((2) as isize);
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A;
        libc::printf(c"-A ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    __empty: EmptyObject,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        libc::printf(c"+B ".as_ptr() as *const libc::c_char);
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut B;
        libc::printf(c"-B ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct D {
    __empty: EmptyObject,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        libc::printf(c"+D ".as_ptr() as *const libc::c_char);
    }
}
impl Destructible for D {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut D;
        libc::printf(c"-D ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct C {
    pub b: bool,
}
impl C {
    pub unsafe fn foo(this: LvalueRef<Self>, __return: *mut A, _a0: LvalueRef<Const<B>>) {
        let this = this.as_ptr() as *mut C;
        let _a0 = _a0.as_ptr() as *const B;
        A::constructor_1(__return, 1);
        return;
    }
    pub unsafe fn bar(this: LvalueRef<Self>, __return: *mut A, _a0: LvalueRef<Const<B>>) {
        let this = this.as_ptr() as *mut C;
        let _a0 = _a0.as_ptr() as *const B;
        A::constructor_1(__return, 4);
        return;
    }
    pub unsafe fn baz(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut C;
        return (*this).b;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        unsafe { C { b: false } }
    }
}
pub static mut c_0: std::cell::LazyCell<C> = std::cell::LazyCell::new(|| unsafe { <C>::default() });
pub unsafe fn qux_1(_a0: LvalueRef<Const<D>>) -> *mut C {
    let _a0 = _a0.as_ptr() as *const D;
    return &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut c_0)) as *mut C;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: MemberFunctionPointer<Option<unsafe fn(LvalueRef<C>, *mut A, LvalueRef<Const<B>>)>> =
        if {
            temporary!(__tmp_0: D = ZeroInitialization::zero_init());
            C::baz(LvalueRef::bind(
                &raw mut (*({
                    temporary!(__tmp_0, D::constructor_1(&raw mut __tmp_0));
                    qux_1(LvalueRef::bind(&mut __tmp_0))
                })),
            ))
        } {
            MemberFunctionPointer::new(Some(
                C::bar as unsafe fn(LvalueRef<C>, *mut A, LvalueRef<Const<B>>),
            ))
        } else {
            MemberFunctionPointer::new(Some(
                C::foo as unsafe fn(LvalueRef<C>, *mut A, LvalueRef<Const<B>>),
            ))
        };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_1: A = ZeroInitialization::zero_init());
        let __range1: *mut A = {
            temporary!(__tmp_2: D = ZeroInitialization::zero_init());
            temporary!(__tmp_3: B = ZeroInitialization::zero_init());
            temporary!(__tmp_1, {
                let _arg0: *mut C = &mut (*({
                    temporary!(__tmp_2, D::constructor_1(&raw mut __tmp_2));
                    qux_1(LvalueRef::bind(&mut __tmp_2))
                }));
                let __callee = d;
                temporary!(__tmp_3, B::constructor_1(&raw mut __tmp_3));
                __callee.call(
                    LvalueRef::bind(_arg0),
                    &raw mut __tmp_1,
                    LvalueRef::bind(&mut __tmp_3),
                )
            })
        };
        let mut __begin1: *mut i32 = A::begin(LvalueRef::bind(&raw mut (*__range1)));
        let mut __end1: *mut i32 = A::end(LvalueRef::bind(&raw mut (*__range1)));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let r: *const i32 = &(*__begin1);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, *r);
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_4: A = ZeroInitialization::zero_init());
        let __range1: *mut A = {
            temporary!(__tmp_5: D = ZeroInitialization::zero_init());
            temporary!(__tmp_6: B = ZeroInitialization::zero_init());
            temporary!(__tmp_4, {
                let __object = &raw mut (*({
                    temporary!(__tmp_5, D::constructor_1(&raw mut __tmp_5));
                    qux_1(LvalueRef::bind(&mut __tmp_5))
                }));
                temporary!(__tmp_6, B::constructor_1(&raw mut __tmp_6));
                C::foo(
                    LvalueRef::bind(__object),
                    &raw mut __tmp_4,
                    LvalueRef::bind(&mut __tmp_6),
                )
            })
        };
        let mut __begin1: *mut i32 = A::begin(LvalueRef::bind(&raw mut (*__range1)));
        let mut __end1: *mut i32 = A::end(LvalueRef::bind(&raw mut (*__range1)));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let r: *const i32 = &(*__begin1);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, *r);
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_8: D = ZeroInitialization::zero_init());
        temporary!(__tmp_9: B = ZeroInitialization::zero_init());
        temporary!(__tmp_7: A = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_7, {
                let _arg0: *mut C = &mut (*({
                    temporary!(__tmp_8, D::constructor_1(&raw mut __tmp_8));
                    qux_1(LvalueRef::bind(&mut __tmp_8))
                }));
                let __callee = d;
                temporary!(__tmp_9, B::constructor_1(&raw mut __tmp_9));
                __callee.call(
                    LvalueRef::bind(_arg0),
                    &raw mut __tmp_7,
                    LvalueRef::bind(&mut __tmp_9),
                )
            });
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_10: A = ZeroInitialization::zero_init());
        let x: *const A = {
            temporary!(__tmp_11: D = ZeroInitialization::zero_init());
            temporary!(__tmp_12: B = ZeroInitialization::zero_init());
            temporary!(__tmp_10, {
                let _arg0: *mut C = &mut (*({
                    temporary!(__tmp_11, D::constructor_1(&raw mut __tmp_11));
                    qux_1(LvalueRef::bind(&mut __tmp_11))
                }));
                let __callee = d;
                temporary!(__tmp_12, B::constructor_1(&raw mut __tmp_12));
                __callee.call(
                    LvalueRef::bind(_arg0),
                    &raw mut __tmp_10,
                    LvalueRef::bind(&mut __tmp_12),
                )
            })
        };
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*x).a[(0) as usize],
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut fp: Option<unsafe fn(*mut A, LvalueRef<Const<D>>, LvalueRef<Const<B>>)> = Some(
        |__return: *mut A, _a0: LvalueRef<Const<D>>, _a1: LvalueRef<Const<B>>| unsafe {
            let _a0 = _a0.as_ptr() as *const D;
            let _a1 = _a1.as_ptr() as *const B;
            A::constructor_1(__return, 7);
            return;
        },
    );
    {
        temporary!(__tmp_13: A = ZeroInitialization::zero_init());
        let __range1: *mut A = {
            temporary!(__tmp_14: D = ZeroInitialization::zero_init());
            temporary!(__tmp_15: B = ZeroInitialization::zero_init());
            temporary!(__tmp_13, {
                let __callee = fp;
                temporary!(__tmp_14, D::constructor_1(&raw mut __tmp_14));
                temporary!(__tmp_15, B::constructor_1(&raw mut __tmp_15));
                __callee.unwrap()(
                    &raw mut __tmp_13,
                    LvalueRef::bind(&mut __tmp_14),
                    LvalueRef::bind(&mut __tmp_15),
                )
            })
        };
        let mut __begin1: *mut i32 = A::begin(LvalueRef::bind(&raw mut (*__range1)));
        let mut __end1: *mut i32 = A::end(LvalueRef::bind(&raw mut (*__range1)));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut r: i32 = *__begin1;
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, r);
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const c_0);
}
