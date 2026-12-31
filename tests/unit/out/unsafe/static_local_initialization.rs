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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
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
        libc::printf(c"+%s ".as_ptr() as *const libc::c_char, (n));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut T);
        libc::printf(c"-%s ".as_ptr() as *const libc::c_char, ((*this).n));
    }
}
pub unsafe fn side_0(mut v: i32) -> i32 {
    libc::printf(c"side%d ".as_ptr() as *const libc::c_char, (v));
    return v;
}
pub unsafe fn use_1() -> LvalueRef<T> {
    t_2_guard.init_unsafe(|| unsafe {
        let __static: Box<T> = {
            let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
            T::constructor_1(&raw mut *__v, c"used".as_ptr());
            __v
        };
        libcc2rs::put_static_value(__static);
        &mut **libcc2rs::LazyStatic::get(&raw mut t_2);
    });
    libc::printf(c"body ".as_ptr() as *const libc::c_char);
    return LvalueRef::bind(&mut (*&mut **libcc2rs::LazyStatic::get(&raw mut t_2)));
}
static mut t_2: libcc2rs::LazyStatic<Box<T>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **libcc2rs::LazyStatic::get(&raw mut t_2),
            ))
        });
        __static
    }
});
static t_2_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn unused_3() {
    t_4_guard.init_unsafe(|| unsafe {
        let __static: Box<T> = {
            let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
            T::constructor_1(&raw mut *__v, c"unused".as_ptr());
            __v
        };
        libcc2rs::put_static_value(__static);
        &mut **libcc2rs::LazyStatic::get(&raw mut t_4);
    });
    x_5_guard.init_unsafe(|| unsafe {
        let __static: i32 = side_0(3);
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut x_5);
    });
    libc::printf(c"in ".as_ptr() as *const libc::c_char);
}
static mut t_4: libcc2rs::LazyStatic<Box<T>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **libcc2rs::LazyStatic::get(&raw mut t_4),
            ))
        });
        __static
    }
});
static t_4_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut x_5: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static x_5_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn order_6(mut b: bool) {
    if b {
        a_7_guard.init_unsafe(|| unsafe {
            let __static: Box<T> = {
                let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
                T::constructor_1(&raw mut *__v, c"a".as_ptr());
                __v
            };
            libcc2rs::put_static_value(__static);
            &mut **libcc2rs::LazyStatic::get(&raw mut a_7);
        });
        c_8_guard.init_unsafe(|| unsafe {
            let __static: Box<T> = {
                let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
                T::constructor_1(&raw mut *__v, c"c".as_ptr());
                __v
            };
            libcc2rs::put_static_value(__static);
            &mut **libcc2rs::LazyStatic::get(&raw mut c_8);
        });
        libc::printf(
            c"%s%s ".as_ptr() as *const libc::c_char,
            ((*&mut **libcc2rs::LazyStatic::get(&raw mut c_8)).n),
            ((*&mut **libcc2rs::LazyStatic::get(&raw mut a_7)).n),
        );
    }
    libc::printf(c"end ".as_ptr() as *const libc::c_char);
}
static mut a_7: libcc2rs::LazyStatic<Box<T>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **libcc2rs::LazyStatic::get(&raw mut a_7),
            ))
        });
        __static
    }
});
static a_7_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut c_8: libcc2rs::LazyStatic<Box<T>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **libcc2rs::LazyStatic::get(&raw mut c_8),
            ))
        });
        __static
    }
});
static c_8_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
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
pub unsafe fn chain_9(mut start: i32) -> i32 {
    n_10_guard.init_unsafe(|| unsafe {
        Node::constructor_1(
            &raw mut (*&mut **libcc2rs::LazyStatic::get(&raw mut n_10)),
            (&raw mut (*&mut **libcc2rs::LazyStatic::get(&raw mut n_10)) as *mut Node),
            side_0(start),
        );
    });
    return (((*(*&mut **libcc2rs::LazyStatic::get(&raw mut n_10)).self_).v)
        + ((((*&mut **libcc2rs::LazyStatic::get(&raw mut n_10)).self_)
            == (&raw mut (*&mut **libcc2rs::LazyStatic::get(&raw mut n_10)) as *mut Node))
            as i32));
}
static mut n_10: libcc2rs::LazyStatic<Box<Node>> =
    libcc2rs::LazyStatic::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
static n_10_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn selfp_11(mut s: i32) -> i32 {
    q_13_guard.init_unsafe(|| unsafe {
        {
            (&raw mut (*(&raw mut (*libcc2rs::LazyStatic::get(&raw mut q_13)))).p).write(
                ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut q_13)) as *mut anon_12)
                    as *mut ::libc::c_void),
            );
            (&raw mut (*(&raw mut (*libcc2rs::LazyStatic::get(&raw mut q_13)))).k).write(side_0(s));
        };
    });
    return (((*libcc2rs::LazyStatic::get(&raw mut q_13)).k)
        + ((((*libcc2rs::LazyStatic::get(&raw mut q_13)).p)
            == ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut q_13)) as *mut anon_12)
                as *mut ::libc::c_void)) as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_12 {
    pub p: *mut ::libc::c_void,
    pub k: i32,
}
static mut q_13: libcc2rs::LazyStatic<anon_12> =
    libcc2rs::LazyStatic::new(|| unsafe { unsafe { <anon_12>::zero_init() } });
static q_13_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn thr_14() {
    t_16_guard.init_unsafe(|| unsafe {
        let __static: Box<T> = {
            let mut __v: Box<T> = Box::new(ZeroInitialization::zero_init());
            FnPtr::<fn(*mut T)>::new(|__return: *mut T| unsafe {
                if (((*libcc2rs::LazyStatic::get(&raw mut n_15)).postfix_inc()) == (0)) {
                    ::libcc2rs::throw_unsafe(
                        (Box::leak(Box::new(1)) as *mut i32),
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
        &mut **libcc2rs::LazyStatic::get(&raw mut t_16);
    });
    libc::printf(
        c"%s ".as_ptr() as *const libc::c_char,
        ((*&mut **libcc2rs::LazyStatic::get(&raw mut t_16)).n),
    );
}
static mut n_15: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
static mut t_16: libcc2rs::LazyStatic<Box<T>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: Box<T> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **libcc2rs::LazyStatic::get(&raw mut t_16),
            ))
        });
        __static
    }
});
static t_16_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn loop_17() -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 5;
        'loop_: while ((i) < (8)) {
            'for_body: {
                first_18_guard.init_unsafe(|| unsafe {
                    let __static: i32 = side_0(i);
                    libcc2rs::put_static_value(__static);
                    libcc2rs::LazyStatic::get(&raw mut first_18);
                });
                r += (*libcc2rs::LazyStatic::get(&raw mut first_18));
            }
            i.prefix_inc();
        }
    }
    return r;
}
static mut first_18: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static first_18_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    use_1();
    use_1();
    unused_3();
    unused_3();
    order_6(false);
    order_6(true);
    order_6(true);
    libc::printf(
        c"%d %d ".as_ptr() as *const libc::c_char,
        (chain_9(4)),
        (chain_9(5)),
    );
    libc::printf(
        c"%d %d ".as_ptr() as *const libc::c_char,
        (selfp_11(7)),
        (selfp_11(8)),
    );
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        thr_14();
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
    thr_14();
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (loop_17()));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
