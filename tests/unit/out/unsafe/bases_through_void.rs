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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct A {
    pub __vptr: VPtr<A_VTable>,
    pub x: i32,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut A, ::std::any::TypeId) -> *mut (),
    pub f: unsafe fn(LvalueRef<A>),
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
        f: |__this| unsafe { A::f(LvalueRef::bind(__this.as_ptr() as *mut A)) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<A>) {
        let __f = (*(this.as_ptr() as *mut A)).__vptr.get().f;
        __f(this)
    }
}
impl A {
    pub unsafe fn f(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).x).write(n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.as_ptr() as *const A;
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_ptr() as *mut A;
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub __base: A,
    pub y: i32,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, B, __base) as *mut B;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe { A::f(LvalueRef::bind(__this.as_ptr() as *mut A)) },
    };
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        A::constructor_1(&raw mut (*this).__base, (n) - (1));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).y).write(n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        A::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).y).write((*_a0).y);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        A::constructor_4(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).y).write((*_a0).y);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Z {
    pub __vptr: VPtr<Z_VTable>,
    pub z: i32,
}
pub struct Z_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Z, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Z),
    pub __destroy: unsafe fn(*mut Z),
}
impl Z {
    const __VTABLE_0: Z_VTable = Z_VTable {
        __type: TypeInfo::of::<Z>(c"1Z"),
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
    };
}
impl Z {
    unsafe fn delete_virtual(__p: *mut Z) {
        let __p = __p as *mut Z;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Z {
    unsafe fn destroy_virtual(this: LvalueRef<Z>) {
        let __p = this.as_ptr() as *mut Z;
        let __p = __p as *mut Z;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Z {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Z>>) {
        let _a0 = _a0.as_ptr() as *const Z;
        (&raw mut (*this).__vptr).write(VPtr::new(&Z::__VTABLE_0));
        (&raw mut (*this).z).write((*_a0).z);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Z::__VTABLE_0));
        (&raw mut (*this).z).write(9);
    }
}
impl Destructible for Z {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Z;
        (&raw mut (*this).__vptr).write(VPtr::new(&Z::__VTABLE_0));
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
pub struct C {
    pub __base: B,
    pub __base_1: Z,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, C, __base.__base) as *mut C;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return (base_ptr!(__p, __base_1) as *mut Z).cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe { A::f(LvalueRef::bind(__this.as_ptr() as *mut A)) },
    };
    const __VTABLE_1: Z_VTable = Z_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, C, __base_1) as *mut C;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (base_ptr!(__p, __base.__base) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, C, __base_1) as *mut C;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, C, __base_1) as *mut C;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl C {
    unsafe fn delete_virtual(__p: *mut C) {
        let __p = base_ptr!(__p, __base_1) as *mut Z;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl C {
    unsafe fn destroy_virtual(this: LvalueRef<C>) {
        let __p = this.as_ptr() as *mut C;
        let __p = base_ptr!(__p, __base_1) as *mut Z;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base, 7);
        Z::constructor_1(&raw mut (*this).__base_1);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&C::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.as_ptr() as *const C;
        B::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        Z::constructor_2(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&C::__VTABLE_1));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_ptr() as *mut C;
        B::constructor_4(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        Z::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&C::__VTABLE_1));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(b, B::constructor_1(2));
    let mut bp: *mut A = &mut b.__base as *mut A;
    let mut vp: *mut ::libc::c_void = {
        let __p = bp;
        if __p.is_null() {
            std::ptr::null_mut()
        } else {
            let __p = __p as *mut A;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<()>()) as *mut ::libc::c_void
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*(vp as *mut A)).x,
        (*(vp as *mut B)).y,
    );
    object!(c, C::constructor_1());
    let mut z: *mut Z = &mut c.__base_1 as *mut Z;
    let mut most: *mut ::libc::c_void = {
        let __p = z;
        if __p.is_null() {
            std::ptr::null_mut()
        } else {
            let __p = __p as *mut Z;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<()>()) as *mut ::libc::c_void
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((most) == ((&mut c as *mut C) as *mut ::libc::c_void)) as i32,
        (*(most as *mut A)).x,
        (*(most as *mut C)).__base_1.z,
    );
    let mut v: *mut ::libc::c_void = (&mut c as *mut C) as *mut ::libc::c_void;
    let mut a: *mut A = v as *mut A;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*a).x,
        ({
            let __object = &raw const (*((type_info_of_0({
                let __p: *const A = a;
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = __p as *mut A;
                    (*__p).__vptr.get().__type.name_unsafe()
                }
            }))
            .as_ptr() as *const std_type_info));
            let _other: *const std_type_info =
                (type_info_of_0(c"1C".as_ptr())).as_ptr() as *const std_type_info;
            std_type_info::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
        }) as i32,
    );
    0
}
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_2 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_3);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_3)) = {
        let __p: *mut Node_2 = Box::leak(Box::new(<Node_2>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_3));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_3))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_2 {
    pub info: std_type_info,
    pub next: *mut Node_2,
}
static mut first_3: std::cell::LazyCell<*mut Node_2> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
}
