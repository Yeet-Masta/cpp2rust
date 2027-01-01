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
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub n: *const libc::c_char,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut n: *const libc::c_char) {
        (&raw mut (*this).n).write(n);
        libc::printf(c"+%s ".as_ptr() as *const libc::c_char, n);
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut T;
        libc::printf(c"-%s ".as_ptr() as *const libc::c_char, (*this).n);
    }
}
pub unsafe fn side_1(mut v: i32) -> i32 {
    libc::printf(c"side%d ".as_ptr() as *const libc::c_char, v);
    return v;
}
pub unsafe fn use_2() -> LvalueRef<T> {
    t_3_guard.init_unsafe(|| unsafe {
        let __static: Box<T> = {
            let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
            T::constructor_1(&raw mut *__v, c"used".as_ptr());
            __v
        };
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const t_3);
    });
    libc::printf(c"body ".as_ptr() as *const libc::c_char);
    return LvalueRef::bind(&mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut t_3)));
}
static mut t_3: std::cell::LazyCell<Box<T>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut t_3),
            ))
        });
        __static
    }
});
static t_3_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn unused_4() {
    t_5_guard.init_unsafe(|| unsafe {
        let __static: Box<T> = {
            let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
            T::constructor_1(&raw mut *__v, c"unused".as_ptr());
            __v
        };
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const t_5);
    });
    x_6_guard.init_unsafe(|| unsafe {
        let __static: i32 = side_1(3);
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const x_6);
    });
    libc::printf(c"in ".as_ptr() as *const libc::c_char);
}
static mut t_5: std::cell::LazyCell<Box<T>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut t_5),
            ))
        });
        __static
    }
});
static t_5_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut x_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::take_static_value() });
static x_6_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn order_7(mut b: bool) {
    if b {
        a_8_guard.init_unsafe(|| unsafe {
            let __static: Box<T> = {
                let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
                T::constructor_1(&raw mut *__v, c"a".as_ptr());
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const a_8);
        });
        c_9_guard.init_unsafe(|| unsafe {
            let __static: Box<T> = {
                let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
                T::constructor_1(&raw mut *__v, c"c".as_ptr());
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const c_9);
        });
        libc::printf(
            c"%s%s ".as_ptr() as *const libc::c_char,
            (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut c_9)).n,
            (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut a_8)).n,
        );
    }
    libc::printf(c"end ".as_ptr() as *const libc::c_char);
}
static mut a_8: std::cell::LazyCell<Box<T>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut a_8),
            ))
        });
        __static
    }
});
static a_8_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut c_9: std::cell::LazyCell<Box<T>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut c_9),
            ))
        });
        __static
    }
});
static c_9_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node {
    pub self_: *mut Node,
    pub v: i32,
}
impl Node {
    pub unsafe fn constructor_1(this: *mut Self, mut s: *mut Node, mut v: i32) {
        (&raw mut (*this).self_).write(s);
        (&raw mut (*this).v).write(v);
        libc::printf(c"node ".as_ptr() as *const libc::c_char);
    }
}
pub unsafe fn chain_10(mut start: i32) -> i32 {
    n_11_guard.init_unsafe(|| unsafe {
        Node::constructor_1(
            &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut n_11)),
            &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut n_11)) as *mut Node,
            side_1(start),
        );
    });
    return ((*(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut n_11)).self_).v)
        + ((((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut n_11)).self_)
            == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut n_11))
                as *mut Node)) as i32);
}
static mut n_11: std::cell::LazyCell<Box<Node>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
static n_11_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn selfp_12(mut s: i32) -> i32 {
    q_14_guard.init_unsafe(|| unsafe {
        {
            (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut q_14)))).p)
                .write(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut q_14))
                        as *mut anon_13) as *mut ::libc::c_void,
                );
            (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut q_14)))).k)
                .write(side_1(s));
        };
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut q_14)).k)
        + ((((*std::cell::LazyCell::force_mut(&mut *&raw mut q_14)).p)
            == ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut q_14)) as *mut anon_13)
                as *mut ::libc::c_void)) as i32);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_13 {
    pub p: *mut ::libc::c_void,
    pub k: i32,
}
static mut q_14: std::cell::LazyCell<anon_13> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <anon_13>::zero_init() } });
static q_14_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn thr_15() {
    t_17_guard.init_unsafe(|| unsafe {
        let __static: Box<T> = {
            let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
            FnPtr::<fn(*mut T)>::new(|__return: *mut T| unsafe {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut n_16)).postfix_inc()) == (0) {
                    ::libcc2rs::throw_unsafe(
                        Box::leak(Box::new(1)) as *mut i32,
                        "int",
                        [("i", |__p| Box::new(__p))],
                    );
                }
                T::constructor_1(__return, c"retry".as_ptr());
                return;
            })
            .call(&raw mut *__v);
            __v
        };
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const t_17);
    });
    libc::printf(
        c"%s ".as_ptr() as *const libc::c_char,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut t_17)).n,
    );
}
static mut n_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut t_17: std::cell::LazyCell<Box<T>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut t_17),
            ))
        });
        __static
    }
});
static t_17_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn loop_18() -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 5;
        'loop_: while (i) < (8) {
            'for_body: {
                first_19_guard.init_unsafe(|| unsafe {
                    let __static: i32 = side_1(i);
                    libcc2rs::put_static_value(__static);
                    std::cell::LazyCell::force(&*&raw const first_19);
                });
                r += *std::cell::LazyCell::force_mut(&mut *&raw mut first_19);
            }
            i.prefix_inc();
        }
    }
    return r;
}
static mut first_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::take_static_value() });
static first_19_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    use_2();
    use_2();
    unused_4();
    unused_4();
    order_7(false);
    order_7(true);
    order_7(true);
    libc::printf(
        c"%d %d ".as_ptr() as *const libc::c_char,
        chain_10(4),
        chain_10(5),
    );
    libc::printf(
        c"%d %d ".as_ptr() as *const libc::c_char,
        selfp_12(7),
        selfp_12(8),
    );
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        thr_15();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(c"caught ".as_ptr() as *const libc::c_char);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    thr_15();
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, loop_18());
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
