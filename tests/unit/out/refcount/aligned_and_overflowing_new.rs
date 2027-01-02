extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub i: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%d ", field!(this, i).read());
    }
}
impl Default for A {
    fn default() -> Self {
        { A { i: 3 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
#[byte_align(128)]
pub struct Big {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(128)]
    pub c: Box<[i8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(256)]
pub struct N {
    #[offset(0)]
    #[byte_size(256)]
    #[array_len(256)]
    pub b: Box<[i8]>,
}
impl N {
    pub fn operator_new_arr(mut n: usize) -> AnyPtr {
        if n != (-1_i32 as usize) {
            printf!(b"new %zu\n", n);
            return libcc2rs::c_malloc(n);
        }
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
                std_bad_alloc::constructor_1(__p.clone());
                __p
            },
            "std::bad_alloc",
            [
                ("St9bad_alloc", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_delete_arr(mut p: AnyPtr) {
        libcc2rs::c_free((p).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: Ptr<A> = libcc2rs::align_object({ (64) as usize }, Ptr::alloc(<A>::default()));
    printf!(
        b"%d %d\n",
        ((a.to_int()).wrapping_rem(64_usize)) as i32,
        field!(a, i).read()
    );
    {
        <A as Destructible>::destroy(LvalueRef::bind((a).clone()))
    };
    libcc2rs::c_free((a).to_any());
    let mut f: Ptr<f32> = libcc2rs::align_object(
        { (256) as usize },
        Ptr::alloc_array((0..10_usize).map(|_| 0_f32).collect::<Box<[f32]>>()),
    );
    elem!(f, 9).write(2_f32);
    printf!(
        b"%d %g\n",
        ((f.to_int()).wrapping_rem(256_usize)) as i32,
        (elem!(f, 9).read()) as f64
    );
    libcc2rs::c_free((f).to_any());
    let mut b: Ptr<Big> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <Big>::default())
            .collect::<Box<[Big]>>(),
    );
    printf!(b"%d\n", ((b.to_int()).wrapping_rem(128_usize)) as i32);
    b.delete();
    let mut q: Ptr<i32> = libcc2rs::align_object({ (32) as usize }, Ptr::alloc(5));
    printf!(
        b"%d %d\n",
        ((q.to_int()).wrapping_rem(32_usize)) as i32,
        q.read()
    );
    libcc2rs::c_free((q).to_any());
    let mut m: AnyPtr = libcc2rs::c_aligned_alloc((512) as usize, 100_usize);
    printf!(b"%d\n", ((m.to_int()).wrapping_rem(512_usize)) as i32);
    libcc2rs::c_free((m).clone());
    let mut big: usize = -1_i32 as usize;
    match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || {
        let mut n: Ptr<N> = {
            let __n = (::std::hint::black_box(big)) as usize;
            let __m = { N::operator_new_arr((__n.saturating_mul(256)) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        N::operator_delete_arr(__m.clone())
                    };
                }
            });
            __m.offset(0).reinterpret_cast::<N>()
        };
        printf!(b"no\n");
        {
            let __p = (n).clone();
            if !__p.is_null() {
                let __m = __p.to_any();
                {
                    N::operator_delete_arr(__m)
                };
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                printf!(b"bad\n");
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut n: Ptr<N> = {
        let __n = (2_usize) as usize;
        let __m = { N::operator_new_arr((__n * 256) as usize) };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                {
                    N::operator_delete_arr(__m.clone())
                };
            }
        });
        __m.offset(0).reinterpret_cast::<N>()
    };
    {
        let __p = (n).clone();
        if !__p.is_null() {
            let __m = __p.to_any();
            {
                N::operator_delete_arr(__m)
            };
        }
    };
    let mut r: Ptr<Box<[i32]>> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    );
    elem!(r.offset((1) as isize).decay(), 2).write(4);
    printf!(b"%d\n", elem!(r.offset((1) as isize).decay(), 2).read());
    r.delete();
    let mut pairs: Ptr<Box<[A]>> = {
        let __n = (3_usize) as usize;
        let __arrays = Ptr::alloc_array(
            (0..__n)
                .map(|_| {
                    (0..2_usize)
                        .map(|_| <A as ZeroInitialization>::zero_init())
                        .collect::<Box<[_]>>()
                })
                .collect::<Box<[Box<[A]>]>>(),
        );
        let mut _elements = ::libcc2rs::ElementsGuard::new({
            let __first = __arrays.clone();
            move |__i| {
                let __p = __first
                    .offset((__i / 2_usize) as isize)
                    .decay()
                    .offset((__i / 1_usize % 2_usize) as isize);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            }
        });
        for __i in 0..__n * 2 {
            let __p = __arrays
                .offset((__i / 2_usize) as isize)
                .decay()
                .offset((__i / 1_usize % 2_usize) as isize);
            (__p.clone()).write(<A>::default());
            _elements.constructed();
        }
        __arrays
    };
    field!(elem!(pairs.offset((2) as isize).decay(), 1), i).write(7);
    {
        let mut i: i32 = 0;
        'loop_: while i < 3 {
            'for_body: {
                printf!(
                    b"%d ",
                    field!(elem!(pairs.offset((i) as isize).decay(), 1), i).read()
                );
            }
            i.prefix_inc();
        }
    }
    {
        let __p = (pairs).clone();
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    printf!(b"\n");
    0
}
pub fn __cpp2rust_init_globals() {}
