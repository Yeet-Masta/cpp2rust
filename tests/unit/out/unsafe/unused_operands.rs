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
pub struct S {
    __empty: EmptyObject,
}
impl S {
    pub unsafe fn f() -> i32 {
        return 3;
    }
    pub unsafe fn foo(this: LvalueRef<Self>) -> *mut S {
        let this = this.as_ptr() as *mut S;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut i_0)) = 0;
        return this;
    }
}
pub static mut i_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut c_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_2() -> S {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut c_1)).prefix_inc();
    return <S>::default();
}
pub unsafe fn r_3() -> LvalueRef<S> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut c_1)) += 10;
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut s_4)));
}
static mut s_4: std::cell::LazyCell<S> = std::cell::LazyCell::new(|| unsafe { <S>::default() });
pub static mut many_5: std::cell::LazyCell<[S; 3]> =
    std::cell::LazyCell::new(|| unsafe { [<S>::default(); 3] });
pub unsafe fn nothing_6(mut p: *mut i32) -> *mut i32 {
    return p;
}
pub static mut n_7: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut::<::libc::c_void>() });
pub unsafe fn fn_8() -> LvalueRef<Const<*mut ::libc::c_void>> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut c_1)) += 1000;
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut n_7)));
}
pub static mut a_9: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3, 4] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct A {
    pub __vptr: VPtr<A_VTable>,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut A, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut A),
    pub __destroy: unsafe fn(*mut A),
    pub copy_assign: unsafe fn(LvalueRef<A>, LvalueRef<Const<A>>) -> LvalueRef<A>,
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        copy_assign: |__this, __a0| unsafe {
            A::copy_assign(LvalueRef::bind(__this.as_ptr() as *mut A), __a0)
        },
    };
    pub unsafe fn copy_assign_virtual(
        this: LvalueRef<A>,
        __a0: LvalueRef<Const<A>>,
    ) -> LvalueRef<A> {
        let __f = (*(this.as_ptr() as *mut A)).__vptr.get().copy_assign;
        __f(this, __a0)
    }
}
impl A {
    unsafe fn delete_virtual(__p: *mut A) {
        let __p = __p as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl A {
    unsafe fn destroy_virtual(this: LvalueRef<A>) {
        let __p = this.as_ptr() as *mut A;
        let __p = __p as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl A {
    pub unsafe fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = this.as_ptr() as *mut A;
        let _a0 = _a0.as_ptr() as *const A;
        libc::puts(c"assign".as_ptr());
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.as_ptr() as *const A;
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
    }
}
pub unsafe fn left_10() -> LvalueRef<A> {
    libc::puts(c"left".as_ptr());
    std::cell::LazyCell::force(&*&raw const x_11);
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut x_11)));
}
static mut x_11: std::cell::LazyCell<A> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: A = {
            let mut __v: A = ZeroInitialization::zero_init();
            A::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut x_11),
            ))
        });
        __static
    }
});
pub unsafe fn right_12() -> LvalueRef<A> {
    libc::puts(c"right".as_ptr());
    std::cell::LazyCell::force(&*&raw const x_13);
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut x_13)));
}
static mut x_13: std::cell::LazyCell<A> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: A = {
            let mut __v: A = ZeroInitialization::zero_init();
            A::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut x_13),
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Q {
    pub __base: P,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        g_2();
        S::f()
    });
    (*({
        g_2();
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut i_0))
    })) = 42;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_1),
        *std::cell::LazyCell::force_mut(&mut *&raw mut i_0),
    );
    let mut s: *mut S = Box::leak(Box::<S>::new(<S>::default())) as *mut S;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        S::foo(LvalueRef::bind(&raw mut (*s)));
        *std::cell::LazyCell::force_mut(&mut *&raw mut i_0)
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        {
            r_3();
            S::f()
        },
        {
            r_3();
            S::f()
        },
    );
    let mut i: i32 = 0;
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut many_5))[(i.postfix_inc()) as usize];
        S::f()
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_1),
        i,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((nothing_6({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut c_1)) += 100;
            std::ptr::null_mut()
        }))
        .is_null()) as i32,
    );
    let mut np: *mut i32 = {
        fn_8();
        std::ptr::null_mut()
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_1),
        ((np).is_null()) as i32,
    );
    let mut b: i32 = 1;
    let mut x: *mut i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut a_9)).as_mut_ptr();
    let mut t: i32 = *{
        b = 4;
        x
    }
    .offset(
        ({
            b *= 2;
            3_i32
        }) as isize,
    );
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, b, t);
    t = *x.offset(
        ({
            b = 3;
            2_i32
        }) as isize,
    );
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, b, t);
    {
        let _arg0: *const A = (right_12()).as_ptr() as *mut A;
        A::copy_assign_virtual(
            LvalueRef::bind(&raw mut (*((left_10()).as_ptr() as *mut A))),
            LvalueRef::bind(_arg0),
        )
    };
    let mut p: P = {
        temporary!(__tmp_0: P = ZeroInitialization::zero_init());
        {
            let __rhs = P { x: 7 };
            let __lhs = temporary!(__tmp_0 = <P>::default());
            (*__lhs) = __rhs;
            (*__lhs).clone()
        }
    };
    let mut q: Q = {
        temporary!(__tmp_1: Q = ZeroInitialization::zero_init());
        {
            let __rhs = Q { __base: P { x: 8 } };
            let __lhs = temporary!(__tmp_1 = <Q>::default());
            (*__lhs) = __rhs;
            (*__lhs).clone()
        }
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, p.x, q.__base.x);
    {
        let __p = s;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const i_0);
    std::cell::LazyCell::force(&*&raw const c_1);
    std::cell::LazyCell::force(&*&raw const many_5);
    std::cell::LazyCell::force(&*&raw const n_7);
    std::cell::LazyCell::force(&*&raw const a_9);
}
