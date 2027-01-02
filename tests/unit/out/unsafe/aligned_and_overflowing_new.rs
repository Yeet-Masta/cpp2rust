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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub i: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut A;
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, (*this).i);
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { i: 3 } }
    }
}
#[repr(C, align(128))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Big {
    pub c: [libc::c_char; 128],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct N {
    pub b: [libc::c_char; 256],
}
impl N {
    pub unsafe fn operator_new_arr(mut n: usize) -> *mut ::libc::c_void {
        if (n) != (-1_i32 as usize) {
            libc::printf(c"new %zu\n".as_ptr() as *const libc::c_char, n);
            return c_malloc(n);
        }
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
                std_bad_alloc::constructor_1(__p);
                __p
            },
            "std::bad_alloc",
            [
                ("St9bad_alloc", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_delete_arr(mut p: *mut ::libc::c_void) {
        c_free(p);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: *mut A = {
        let __m = c_aligned_malloc((4_usize) as usize, (64) as usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                c_free(__m.clone());
            }
        });
        let __p = __m as *mut A;
        (__p).write(<A>::default());
        __p
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((a as usize).wrapping_rem(64_usize)) as i32,
        (*a).i,
    );
    <A as Destructible>::destroy(LvalueRef::bind(&raw mut (*a)));
    c_free(a as *mut ::libc::c_void);
    let mut f: *mut f32 = {
        let __n = (10_usize) as usize;
        let __m = c_aligned_malloc((__n * 4) as usize, (256) as usize);
        __m as *mut f32
    };
    (*f.offset((9) as isize)) = 2_f32;
    libc::printf(
        c"%d %g\n".as_ptr() as *const libc::c_char,
        ((f as usize).wrapping_rem(256_usize)) as i32,
        (*f.offset((9) as isize)) as f64,
    );
    c_free(f as *mut ::libc::c_void);
    let mut b: *mut Big = Box::leak(
        (0..2_usize)
            .map(|_| <Big>::default())
            .collect::<Box<[Big]>>(),
    )
    .as_mut_ptr();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((b as usize).wrapping_rem(128_usize)) as i32,
    );
    {
        let __p = b;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Big>(),
            )))
        }
    };
    let mut q: *mut i32 = {
        let __m = c_aligned_malloc((4_usize) as usize, (32) as usize);
        if __m.is_null() {
            __m as *mut i32
        } else {
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    c_free(__m.clone());
                }
            });
            let __p = __m as *mut i32;
            (__p).write(5);
            __p
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((q as usize).wrapping_rem(32_usize)) as i32,
        *q,
    );
    c_free(q as *mut ::libc::c_void);
    let mut m: *mut ::libc::c_void = c_aligned_malloc(100_usize, (512) as usize);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((m as usize).wrapping_rem(512_usize)) as i32,
    );
    c_free(m);
    let mut big: usize = -1_i32 as usize;
    match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || unsafe {
        let mut n: *mut N = {
            let __n = (::libcc2rs::volatile_load_unsafe(&mut big)) as usize;
            let __m = N::operator_new_arr((__n.saturating_mul(256)) as usize);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    N::operator_delete_arr(__m.clone());
                }
            });
            __m as *mut N
        };
        libc::printf(c"no\n".as_ptr() as *const libc::c_char);
        {
            let __p = n;
            if !__p.is_null() {
                let __m = __p as *mut ::libc::c_void;
                N::operator_delete_arr(__m);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"bad\n".as_ptr() as *const libc::c_char);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut n: *mut N = {
        let __n = (2_usize) as usize;
        let __m = N::operator_new_arr((__n * 256) as usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                N::operator_delete_arr(__m.clone());
            }
        });
        __m as *mut N
    };
    {
        let __p = n;
        if !__p.is_null() {
            let __m = __p as *mut ::libc::c_void;
            N::operator_delete_arr(__m);
        }
    };
    let mut r: *mut [i32; 3] = Box::leak(
        (0..2_usize)
            .map(|_| [0_i32; 3])
            .collect::<Box<[[i32; 3]]>>(),
    )
    .as_mut_ptr();
    (*r.offset((1) as isize))[(2) as usize] = 4;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*r.offset((1) as isize))[(2) as usize],
    );
    {
        let __p = r;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<[i32; 3]>(),
            )))
        }
    };
    let mut pairs: *mut [A; 2] = {
        let __n = (3_usize) as usize;
        let __arrays = libcc2rs::leak_array(Box::leak(
            (0..__n)
                .map(|_| <[A; 2] as ZeroInitialization>::zero_init())
                .collect::<Box<[[A; 2]]>>(),
        ));
        let mut _elements = ::libcc2rs::ElementsGuard::new({
            let __first = __arrays.clone();
            move |__i| {
                let __p = __first.cast::<A>().add(__i);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            }
        });
        for __i in 0..__n * 2 {
            let __p = __arrays.cast::<A>().add(__i);
            (__p).write(<A>::default());
            _elements.constructed();
        }
        __arrays
    };
    (*pairs.offset((2) as isize))[(1) as usize].i = 7;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (3) {
            'for_body: {
                libc::printf(
                    c"%d ".as_ptr() as *const libc::c_char,
                    (*pairs.offset((i) as isize))[(1) as usize].i,
                );
            }
            i.prefix_inc();
        }
    }
    {
        let __p = pairs;
        if !__p.is_null() {
            let __n = libcc2rs::take_array_length(__p);
            for __i in (0..__n).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
