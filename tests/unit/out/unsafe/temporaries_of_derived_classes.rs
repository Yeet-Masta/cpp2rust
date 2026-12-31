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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub __vptr: VPtr<B_VTable>,
    pub b: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut B, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut B),
    pub __destroy: unsafe fn(*mut B),
    pub n: unsafe fn(LvalueRef<Const<B>>, *mut Vec<libc::c_char>),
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
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        n: |__this, __a0| unsafe { B::n(LvalueRef::bind((__this.as_ptr() as *const B)), __a0) },
    };
    pub unsafe fn n_virtual(this: LvalueRef<Const<B>>, __a0: *mut Vec<libc::c_char>) {
        let __f = (*(this.as_ptr() as *const B)).__vptr.get().n;
        __f(this, __a0)
    }
}
impl Polymorphic for B {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut B) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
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
    pub unsafe fn n(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const B);
        __return.write(
            std::slice::from_raw_parts(
                (c"B".as_ptr()),
                (0..).take_while(|&i| *(c"B".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).b).write(1);
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"~B ".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct D {
    pub __base: B,
    pub s: Vec<libc::c_char>,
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
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        n: |__this, __a0| unsafe {
            D::n(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const B), D, __base) as *const D),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn n_virtual(this: LvalueRef<Const<D>>, __a0: *mut Vec<libc::c_char>) {
        B::n_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const D), __base) as *const B)),
            __a0,
        )
    }
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl Polymorphic for D {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut D) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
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
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        B::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).s).write((*s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        (*this).__base.b = 2;
    }
    pub unsafe fn n(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const D);
        __return.write({
            let mut __s =
                ::std::slice::from_raw_parts((c"D".as_ptr()), libc::strlen((c"D".as_ptr())))
                    .to_vec();
            __s.extend_from_slice((&(*this).s));
            __s
        });
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).s).write(((*_a0).s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
impl Destructible for D {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut D);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"~D ".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn f_0(__return: *mut Vec<libc::c_char>, b: LvalueRef<Const<B>>) {
    let b = (b.as_ptr() as *const B);
    B::n_virtual(LvalueRef::bind(&raw const (*b)), __return);
    return;
}
pub unsafe fn g_1(__return: *mut Vec<libc::c_char>, b: RvalueRef<B>) {
    let b = (b.as_ptr() as *mut B);
    __return.write({
        let mut __tmp2 = ({
            let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
            B::n_virtual(LvalueRef::bind(&raw const (*b)), &raw mut __v);
            __v
        });
        __tmp2.pop();
        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
            (c"&&".as_ptr()),
            (0..).position(|i| *(c"&&".as_ptr()).add(i) == 0).unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    });
    return;
}
pub unsafe fn mk_2(__return: *mut D) {
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        D::constructor_1(
            __return,
            ParameterObject::bind(temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"mk".as_ptr()),
                    (0..).take_while(|&i| *(c"mk".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            )),
        )
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P {
    pub p: i32,
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P {
    fn default() -> Self {
        unsafe { P { p: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct M {
    pub m: i32,
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        unsafe { M { m: 6 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Q {
    pub __base: P,
    pub __base_1: M,
    pub q: i32,
}
impl Upcast<P> for Q {
    unsafe fn upcast(__p: *mut Q) -> *mut P {
        (base_ptr!(__p, __base) as *mut P)
    }
}
impl Downcast<Q> for P {
    unsafe fn downcast(__p: *mut P) -> *mut Q {
        (derived_ptr!(__p, Q, __base) as *mut Q)
    }
}
impl Upcast<M> for Q {
    unsafe fn upcast(__p: *mut Q) -> *mut M {
        (base_ptr!(__p, __base_1) as *mut M)
    }
}
impl Downcast<Q> for M {
    unsafe fn downcast(__p: *mut M) -> *mut Q {
        (derived_ptr!(__p, Q, __base_1) as *mut Q)
    }
}
impl Q {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32) {
        (&raw mut (*this).__base).write(<P>::default());
        (&raw mut (*this).__base_1).write(<M>::default());
        (&raw mut (*this).q).write(x);
    }
}
impl Default for Q {
    fn default() -> Self {
        unsafe {
            Q {
                __base: <P>::default(),
                __base_1: <M>::default(),
                q: 7,
            }
        }
    }
}
pub unsafe fn h_3(m: LvalueRef<Const<M>>) -> i32 {
    let m = (m.as_ptr() as *const M);
    return (((*m).m) + ((*(derived_ptr!(m, Q, __base_1) as *const Q)).q));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct R {
    pub r: *const B,
}
pub unsafe fn dflt_4(__return: *mut Vec<libc::c_char>, b: LvalueRef<Const<B>>) {
    let b = (b.as_ptr() as *const B);
    B::n_virtual(LvalueRef::bind(&raw const (*b)), __return);
    return;
}
pub unsafe fn pass_5(b: LvalueRef<Const<B>>) -> LvalueRef<Const<B>> {
    let b = (b.as_ptr() as *const B);
    return LvalueRef::bind(b);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: D = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_1,
                        f_0(
                            &raw mut __tmp_1,
                            LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_2,
                                    D::constructor_1(
                                        &raw mut __tmp_2,
                                        ParameterObject::bind(temporary!(
                                            __tmp_3 = std::slice::from_raw_parts(
                                                (c"x".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"x".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        ))
                                    )
                                )))
                                .__base
                            ),
                        )
                    ))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_7: D = ZeroInitialization::zero_init());
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: D = ZeroInitialization::zero_init());
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: D = ZeroInitialization::zero_init());
        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (({
                match (({
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                            (&(*temporary!(
                                __tmp_6,
                                f_0(
                                    &raw mut __tmp_6,
                                    LvalueRef::bind(
                                        &(*(temporary!(__tmp_7, mk_2(&raw mut __tmp_7,)))).__base
                                    ),
                                )
                            ))),
                        ));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_5,) => {
                        (*__tmp_5).put_str(&string_bytes(
                            (&(*temporary!(
                                __tmp_8,
                                g_1(
                                    &raw mut __tmp_8,
                                    RvalueRef::bind(
                                        &mut (*(temporary!(__tmp_9, mk_2(&raw mut __tmp_9,))))
                                            .__base
                                    ),
                                )
                            ))),
                        ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_10,
                            dflt_4(
                                &raw mut __tmp_10,
                                LvalueRef::bind(
                                    &(*(temporary!(
                                        __tmp_11,
                                        D::constructor_1(
                                            &raw mut __tmp_11,
                                            ParameterObject::bind(temporary!(
                                                __tmp_12 = std::slice::from_raw_parts(
                                                    (c"def".as_ptr()),
                                                    (0..)
                                                        .take_while(
                                                            |&i| *(c"def".as_ptr()).add(i) != 0
                                                        )
                                                        .count()
                                                        + 1
                                                )
                                                .to_vec()
                                            ))
                                        )
                                    )))
                                    .__base
                                ),
                            )
                        ))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    temporary!(__tmp_13: D = ZeroInitialization::zero_init());
    let b: *const B = {
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &(*(temporary!(
            __tmp_13,
            D::constructor_1(
                &raw mut __tmp_13,
                ParameterObject::bind(temporary!(
                    __tmp_14 = std::slice::from_raw_parts(
                        (c"life".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"life".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))
            )
        )))
        .__base
    };
    {
        temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_15,
                            B::n_virtual(LvalueRef::bind(&raw const (*b)), &raw mut __tmp_15,)
                        ))),
                    ));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*b).b));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    temporary!(__tmp_16: D = ZeroInitialization::zero_init());
    let c: *mut B = &mut (*(temporary!(__tmp_16, mk_2(&raw mut __tmp_16,)))).__base;
    {
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_17,
                        B::n_virtual(LvalueRef::bind(&raw const (*c)), &raw mut __tmp_17,)
                    ))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_21: Q = ZeroInitialization::zero_init());
        temporary!(__tmp_22: Q = ZeroInitialization::zero_init());
        temporary!(__tmp_23: Q = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_20 = {
                    h_3(LvalueRef::bind(
                        &(*(temporary!(__tmp_21 = <Q>::default()))).__base_1,
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_20));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_19,) => {
                    (*__tmp_19).put(
                        (h_3(LvalueRef::bind(
                            &(*(temporary!(__tmp_22, Q::constructor_2(&raw mut __tmp_22, 9))))
                                .__base_1,
                        ))),
                    );
                    &raw mut (*__tmp_19)
                }
            } as *mut Stream),)
            {
                (__tmp_18,) => {
                    (*__tmp_18).put(
                        (h_3(LvalueRef::bind(
                            &(*(temporary!(__tmp_23 = <Q>::default()))).__base_1,
                        ))),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_24: D = ZeroInitialization::zero_init());
        let mut r: R = {
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            R {
                r: &(*(temporary!(
                    __tmp_24,
                    D::constructor_1(
                        &raw mut __tmp_24,
                        ParameterObject::bind(temporary!(
                            __tmp_25 = std::slice::from_raw_parts(
                                (c"agg".as_ptr()),
                                (0..)
                                    .take_while(|&i| *(c"agg".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    )
                )))
                .__base,
            }
        };
        {
            temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_26,
                            B::n_virtual(LvalueRef::bind(&raw const (*r.r)), &raw mut __tmp_26,)
                        ))),
                    ));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            }
        };
    }
    {
        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: D = ZeroInitialization::zero_init());
        temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_27,
                        B::n_virtual(
                            LvalueRef::bind(
                                &raw const (*((pass_5(LvalueRef::bind(
                                    &(*(temporary!(
                                        __tmp_28,
                                        D::constructor_1(
                                            &raw mut __tmp_28,
                                            ParameterObject::bind(temporary!(
                                                __tmp_29 = std::slice::from_raw_parts(
                                                    (c"p".as_ptr()),
                                                    (0..)
                                                        .take_while(
                                                            |&i| *(c"p".as_ptr()).add(i) != 0
                                                        )
                                                        .count()
                                                        + 1
                                                )
                                                .to_vec()
                                            ))
                                        )
                                    )))
                                    .__base
                                ),))
                                .as_ptr()
                                    as *const B))
                            ),
                            &raw mut __tmp_27,
                        )
                    ))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["1B"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut D = Box::leak(Box::new(<D>::zero_init()));
                {
                    temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    D::constructor_1(
                        __p,
                        ParameterObject::bind(temporary!(
                            __tmp_30 = std::slice::from_raw_parts(
                                (c"t".as_ptr()),
                                (0..).take_while(|&i| *(c"t".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                    )
                };
                __p
            },
            "D",
            [
                ("1D", |__p| Box::new(__p)),
                ("1B", |__p| Box::new((base_ptr!(__p, __base) as *mut B))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut B>("1B") {
                let e: *const B = __thrown;
                {
                    temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                (&(*temporary!(
                                    __tmp_31,
                                    B::n_virtual(
                                        LvalueRef::bind(&raw const (*e)),
                                        &raw mut __tmp_31,
                                    )
                                ))),
                            ));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    temporary!(__tmp_32: Q = ZeroInitialization::zero_init());
    let m: *const M = &(*(temporary!(__tmp_32, Q::constructor_2(&raw mut __tmp_32, 3)))).__base_1;
    {
        {
            let mut __tmp_33 = { h_3(LvalueRef::bind(m)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_33));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    st_6_guard.init_unsafe(|| unsafe {
        let __static: *const B = {
            let __tmp_34 = libcc2rs::StaticTemporary::<D>::new();
            &(*({
                __tmp_34.init({
                    temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let mut __v: D = ZeroInitialization::zero_init();
                        D::constructor_1(
                            &raw mut __v,
                            ParameterObject::bind(temporary!(
                                __tmp_35 = std::slice::from_raw_parts(
                                    (c"st".as_ptr()),
                                    (0..).take_while(|&i| *(c"st".as_ptr()).add(i) != 0).count()
                                        + 1
                                )
                                .to_vec()
                            )),
                        );
                        __v
                    }
                });
                libcc2rs::register_exit_handler(Box::new(move || unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(&mut *__tmp_34.get_mut()))
                }));
                &mut *__tmp_34.get_mut()
            }))
            .__base
        };
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut st_6);
    });
    {
        temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_36,
                        B::n_virtual(
                            LvalueRef::bind(
                                &raw const (*(*libcc2rs::LazyStatic::get(&raw mut st_6)))
                            ),
                            &raw mut __tmp_36,
                        )
                    ))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut l: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<B>>)> =
        FnPtr::<fn(*mut Vec<libc::c_char>, LvalueRef<Const<B>>)>::new(
            |__return: *mut Vec<libc::c_char>, b: LvalueRef<Const<B>>| unsafe {
                let b = (b.as_ptr() as *const B);
                B::n_virtual(LvalueRef::bind(&raw const (*b)), __return);
                return;
            },
        );
    {
        temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: D = ZeroInitialization::zero_init());
        temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_37,
                        l.call(
                            &raw mut __tmp_37,
                            LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_38,
                                    D::constructor_1(
                                        &raw mut __tmp_38,
                                        ParameterObject::bind(temporary!(
                                            __tmp_39 = std::slice::from_raw_parts(
                                                (c"lam".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"lam".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        ))
                                    )
                                )))
                                .__base
                            ),
                        )
                    ))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
static mut st_6: libcc2rs::LazyStatic<*const B> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static st_6_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn __cpp2rust_init_globals() {}
