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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            operator_delete_0((__p as *mut ::libc::c_void));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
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
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            operator_delete_0((__p as *mut ::libc::c_void));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_alloc,
                    __base
                ) as *const std_bad_alloc),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_alloc), __base) as *const std_exception),
        ))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = (this.as_ptr() as *mut std_bad_alloc);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_alloc);
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_alloc);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_alloc);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
pub static mut news_1: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub static mut deletes_2: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub static mut bytes_3: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_usize });
pub unsafe fn operator_new_4(mut n: usize) -> *mut ::libc::c_void {
    (*libcc2rs::LazyStatic::get(&raw mut news_1)).prefix_inc();
    (*libcc2rs::LazyStatic::get(&raw mut bytes_3)) =
        (*libcc2rs::LazyStatic::get(&raw mut bytes_3)).wrapping_add(n);
    {
        let mut p: *mut ::libc::c_void = c_malloc((n));
        if !(p).is_null() {
            return p;
        }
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
                Box::new((base_ptr!(__p, __base) as *mut std_exception))
            }),
        ],
    );
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_delete_0(mut p: *mut ::libc::c_void) {
    (*libcc2rs::LazyStatic::get(&raw mut deletes_2)).prefix_inc();
    c_free((p));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct N {
    pub v: i32,
    pub l: *mut N,
    pub r: *mut N,
}
impl N {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).l).write(std::ptr::null_mut());
        (&raw mut (*this).r).write(std::ptr::null_mut());
    }
}
impl Destructible for N {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut N);
        {
            let __p = (*this).l;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
                operator_delete_0((__p as *mut ::libc::c_void));
            }
        };
        {
            let __p = (*this).r;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
                operator_delete_0((__p as *mut ::libc::c_void));
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub __vptr: VPtr<B_VTable>,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut B, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut B),
    pub __destroy: unsafe fn(*mut B),
    pub f: unsafe fn(LvalueRef<B>) -> i32,
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            operator_delete_0((__p as *mut ::libc::c_void));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe { B::f(LvalueRef::bind((__this.as_ptr() as *mut B))) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<B>) -> i32 {
        let __f = (*(this.as_ptr() as *mut B)).__vptr.get().f;
        __f(this)
    }
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = (this.as_ptr() as *mut B);
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut B);
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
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
pub struct D {
    pub __base: B,
    pub q: [i32; 4],
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            operator_delete_0((__p as *mut ::libc::c_void));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            D::f(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut B), D, __base) as *mut D),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<D>) -> i32 {
        B::f_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut D), __base) as *mut B),
        ))
    }
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = (this.as_ptr() as *mut D);
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut D);
        return (*this).q[(3) as usize];
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).q).write(std::array::from_fn::<_, 4, _>(|__i: usize| (*_a0).q[(__i)]));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = (_a0.as_ptr() as *mut D);
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).q).write(std::array::from_fn::<_, 4, _>(|__i: usize| (*_a0).q[(__i)]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).q).write([1, 2, 3, 4]);
    }
}
pub unsafe fn insert_5(n: LvalueRef<*mut N>, mut v: i32) {
    let n = (n.as_ptr() as *mut *mut N);
    if !(!(*n).is_null()) {
        (*n) = {
            let __m = operator_new_4(24_usize);
            let __p = (__m as *mut N);
            N::constructor_1(__p, v);
            __p
        };
    } else {
        ({
            let _n: *mut *mut N = if ((v) < ((*(*n)).v)) {
                (&mut (*(*n)).l as *mut *mut N)
            } else {
                (&mut (*(*n)).r as *mut *mut N)
            };
            let _v: i32 = v;
            insert_5(LvalueRef::bind(_n), _v)
        });
    }
}
pub unsafe fn depth_6(mut n: *const N) -> i32 {
    return if !(n).is_null() {
        ((1) + (if ((depth_6(((*n).l).cast_const())) > (depth_6(((*n).r).cast_const()))) {
            depth_6(((*n).l).cast_const())
        } else {
            depth_6(((*n).r).cast_const())
        }))
    } else {
        0
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut root: *mut N = std::ptr::null_mut();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                insert_5(LvalueRef::bind(&mut root), (((i) * (37)) % (50)));
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (depth_6((root).cast_const())),
        (*libcc2rs::LazyStatic::get(&raw mut news_1)),
        (*libcc2rs::LazyStatic::get(&raw mut deletes_2)),
    );
    {
        let __p = root;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            operator_delete_0((__p as *mut ::libc::c_void));
        }
    };
    libc::printf(
        c"%d %d %zu\n".as_ptr() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut news_1)),
        (*libcc2rs::LazyStatic::get(&raw mut deletes_2)),
        (*libcc2rs::LazyStatic::get(&raw mut bytes_3)),
    );
    let mut a: *mut i32 = {
        let __n = (10_usize) as usize;
        let __m = operator_new_4((__n * 4));
        (__m as *mut i32)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*a.offset((i) as isize)) = i;
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*a.offset((9) as isize)),
        (*libcc2rs::LazyStatic::get(&raw mut news_1)),
    );
    {
        let __p = a;
        if !__p.is_null() {
            let __m = (__p as *mut ::libc::c_void);
            operator_delete_0(__m);
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut deletes_2)),
    );
    let mut b: *mut B = (base_ptr!(
        {
            let __m = operator_new_4(24_usize);
            let __p = (__m as *mut D);
            D::constructor_1(__p);
            __p
        },
        __base
    ) as *mut B);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (B::f_virtual(LvalueRef::bind(&raw mut (*b)))),
    );
    {
        let __p = b;
        if !__p.is_null() {
            let __p = (__p as *mut B);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut news_1)),
        (*libcc2rs::LazyStatic::get(&raw mut deletes_2)),
    );
    let mut p: *mut ::libc::c_void = operator_new_4(40_usize);
    operator_delete_0(p);
    libc::printf(
        c"%d %d %zu\n".as_ptr() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut news_1)),
        (*libcc2rs::LazyStatic::get(&raw mut deletes_2)),
        (*libcc2rs::LazyStatic::get(&raw mut bytes_3)),
    );
    let mut d: *mut f64 = {
        let __m = operator_new_4(8_usize);
        if __m.is_null() {
            (__m as *mut f64)
        } else {
            let __p = (__m as *mut f64);
            (__p).write(2.5_f64);
            __p
        }
    };
    libc::printf(
        c"%g %d\n".as_ptr() as *const libc::c_char,
        (*d),
        (*libcc2rs::LazyStatic::get(&raw mut news_1)),
    );
    {
        let __p = d;
        if !__p.is_null() {
            operator_delete_0((__p as *mut ::libc::c_void));
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut deletes_2)),
    );
    let mut pp: *mut *mut i32 = {
        let __m = operator_new_4(8_usize);
        let __p = (__m as *mut *mut i32);
        (__p).write({
            let __m = operator_new_4(4_usize);
            let __p = (__m as *mut i32);
            (__p).write(6);
            __p
        });
        __p
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*(*pp)));
    {
        let __p = (*pp);
        if !__p.is_null() {
            operator_delete_0((__p as *mut ::libc::c_void));
        }
    };
    {
        let __p = pp;
        if !__p.is_null() {
            operator_delete_0((__p as *mut ::libc::c_void));
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut news_1)),
        (*libcc2rs::LazyStatic::get(&raw mut deletes_2)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut news_1);
    libcc2rs::LazyStatic::get(&raw mut deletes_2);
    libcc2rs::LazyStatic::get(&raw mut bytes_3);
}
