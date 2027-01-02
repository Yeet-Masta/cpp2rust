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
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct N {
    pub v: i32,
    pub p: *mut libc::c_char,
}
impl N {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).p).write(
            Box::leak(
                (0..4_usize)
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            )
            .as_mut_ptr(),
        );
        (*(*this).p.offset((0) as isize)) = ((('a' as libc::c_char) as i32) + (v)) as libc::c_char;
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<N>>) {
        let o = o.as_ptr() as *const N;
        N::constructor_1(this, (*o).v);
    }
}
impl Destructible for N {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut N;
        {
            let __p = (*this).p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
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
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    pub k: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
    pub vmake: unsafe fn(LvalueRef<Base>, *mut N, ParameterObject<N>),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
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
        vmake: |__this, __a0, __a1| unsafe {
            Base::vmake(LvalueRef::bind(__this.as_ptr() as *mut Base), __a0, __a1)
        },
    };
    pub unsafe fn vmake_virtual(this: LvalueRef<Base>, __a0: *mut N, __a1: ParameterObject<N>) {
        let __f = (*(this.as_ptr() as *mut Base)).__vptr.get().vmake;
        __f(this, __a0, __a1)
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_ptr() as *mut Base;
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn make(
        this: LvalueRef<Const<Self>>,
        __return: *mut N,
        mut a: i32,
        o: LvalueRef<Const<N>>,
    ) {
        let this = this.as_ptr() as *const Base;
        let o = o.as_ptr() as *const N;
        N::constructor_1(__return, (((*this).k) + (a)) + ((*o).v));
        return;
    }
    pub unsafe fn vmake(this: LvalueRef<Self>, __return: *mut N, o: ParameterObject<N>) {
        let o = o.as_ptr() as *mut N;
        let this = this.as_ptr() as *mut Base;
        N::constructor_1(__return, ((*o).v) + (1));
        return;
    }
    pub unsafe fn text(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>, mut n: i32) {
        let this = this.as_ptr() as *mut Base;
        __return.write(
            vec!['x' as libc::c_char; (n as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub unsafe fn next(this: RvalueRef<Self>, __return: *mut N) {
        let this = this.as_ptr() as *mut Base;
        N::constructor_1(__return, ((*this).k) + (9));
        return;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.as_ptr() as *const Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).k).write(1);
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Other {
    pub __vptr: VPtr<Other_VTable>,
    pub pad: i64,
}
pub struct Other_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Other, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Other),
    pub __destroy: unsafe fn(*mut Other),
}
impl Other {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Other>(c"5Other"),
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
impl Other {
    unsafe fn delete_virtual(__p: *mut Other) {
        let __p = __p as *mut Other;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Other {
    unsafe fn destroy_virtual(this: LvalueRef<Other>) {
        let __p = this.as_ptr() as *mut Other;
        let __p = __p as *mut Other;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Other {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Other>>) {
        let _a0 = _a0.as_ptr() as *const Other;
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
        (&raw mut (*this).pad).write((*_a0).pad);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
        (&raw mut (*this).pad).write(5_i64);
    }
}
impl Destructible for Other {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Other;
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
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
pub struct Derived {
    pub __base: Other,
    pub __base_1: Base,
}
impl Derived {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Derived, __base) as *mut Derived;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base_1) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Derived, __base) as *mut Derived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Derived, __base) as *mut Derived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Derived, __base_1) as *mut Derived;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return (base_ptr!(__p, __base) as *mut Other).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Derived, __base_1) as *mut Derived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Derived, __base_1) as *mut Derived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        vmake: |__this, __a0, __a1| unsafe {
            Derived::vmake(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *mut Base, Derived, __base_1) as *mut Derived,
                ),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn vmake_virtual(this: LvalueRef<Derived>, __a0: *mut N, __a1: ParameterObject<N>) {
        Base::vmake_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *mut Derived, __base_1) as *mut Base),
            __a0,
            __a1,
        )
    }
}
impl Derived {
    unsafe fn delete_virtual(__p: *mut Derived) {
        let __p = base_ptr!(__p, __base) as *mut Other;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Derived {
    unsafe fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_ptr() as *mut Derived;
        let __p = base_ptr!(__p, __base) as *mut Other;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub unsafe fn vmake(this: LvalueRef<Self>, __return: *mut N, o: ParameterObject<N>) {
        let o = o.as_ptr() as *mut N;
        let this = this.as_ptr() as *mut Derived;
        N::constructor_1(__return, ((*o).v) + (2));
        return;
    }
    pub unsafe fn own(this: LvalueRef<Self>, __return: *mut N) {
        let this = this.as_ptr() as *mut Derived;
        N::constructor_1(__return, 3);
        return;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.as_ptr() as *const Derived;
        Other::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        Base::constructor_2(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Derived::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_ptr() as *mut Derived;
        Other::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        Base::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Derived::__VTABLE_1));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Other::constructor_1(&raw mut (*this).__base);
        Base::constructor_1(&raw mut (*this).__base_1);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Derived::__VTABLE_1));
    }
}
pub unsafe fn invoke_1(
    __return: *mut N,
    mut f: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Derived>, *mut N)>>,
    t: LvalueRef<Derived>,
) {
    let t = t.as_ptr() as *mut Derived;
    f.call(LvalueRef::bind(t), __return);
    return;
}
pub unsafe fn invoke_2(
    __return: *mut Vec<libc::c_char>,
    mut f: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, *mut Vec<libc::c_char>, i32)>>,
    t: LvalueRef<Base>,
    a: RvalueRef<i32>,
) {
    let t = t.as_ptr() as *mut Base;
    let a = a.as_ptr() as *mut i32;
    f.call(LvalueRef::bind(t), __return, *a);
    return;
}
pub unsafe fn invoke_3(
    __return: *mut N,
    mut f: MemberFunctionPointer<Option<unsafe fn(RvalueRef<Base>, *mut N)>>,
    t: RvalueRef<Base>,
) {
    let t = t.as_ptr() as *mut Base;
    f.call(RvalueRef::bind(t), __return);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(b, Base::constructor_1());
    object!(d, Derived::constructor_1());
    d.__base_1.k = 4;
    let mut m: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<Base>>, *mut N, i32, LvalueRef<Const<N>>)>,
    > = MemberFunctionPointer::new(Some(
        Base::make as unsafe fn(LvalueRef<Const<Base>>, *mut N, i32, LvalueRef<Const<N>>),
    ));
    let mut v: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Base>, *mut N, ParameterObject<N>)>,
    > = MemberFunctionPointer::new(Some(
        Base::vmake_virtual as unsafe fn(LvalueRef<Base>, *mut N, ParameterObject<N>),
    ));
    object!(a, N, |a| {
        temporary!(__tmp_0: N = ZeroInitialization::zero_init());
        {
            let __callee = m;
            temporary!(__tmp_0, N::constructor_1(&raw mut __tmp_0, 3));
            __callee.call(LvalueRef::bind(&b), a, 2, LvalueRef::bind(&mut __tmp_0))
        }
    });
    object!(c, N, |c| m.call(
        LvalueRef::bind(&(*(&mut d.__base_1 as *mut Base))),
        c,
        1,
        LvalueRef::bind(&a),
    ));
    libc::printf(
        c"%d %c %d\n".as_ptr() as *const libc::c_char,
        a.v,
        (*a.p.offset((0) as isize)) as i32,
        c.v,
    );
    object!(e, N, |e| {
        temporary!(__tmp_1: N = ZeroInitialization::zero_init());
        {
            let __callee = v;
            temporary!(
                __tmp_1,
                N::constructor_2(&raw mut __tmp_1, LvalueRef::bind(&a))
            );
            __callee.call(
                LvalueRef::bind(&mut b),
                e,
                ParameterObject::bind(&mut __tmp_1),
            )
        }
    });
    object!(f, N, |f| {
        temporary!(__tmp_2: N = ZeroInitialization::zero_init());
        {
            let __callee = v;
            temporary!(
                __tmp_2,
                N::constructor_2(&raw mut __tmp_2, LvalueRef::bind(&a))
            );
            __callee.call(
                LvalueRef::bind(&mut d.__base_1),
                f,
                ParameterObject::bind(&mut __tmp_2),
            )
        }
    });
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, e.v, f.v);
    let mut dm: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<Derived>>, *mut N, i32, LvalueRef<Const<N>>)>,
    > = (m).convert::<unsafe fn(LvalueRef<Const<Derived>>, *mut N, i32, LvalueRef<Const<N>>)>(
        (::std::mem::offset_of!(Derived, __base_1)) as isize,
    );
    object!(g, N, |g| {
        temporary!(__tmp_3: N = ZeroInitialization::zero_init());
        {
            let __callee = dm;
            temporary!(__tmp_3, N::constructor_1(&raw mut __tmp_3, 0));
            __callee.call(LvalueRef::bind(&d), g, 1, LvalueRef::bind(&mut __tmp_3))
        }
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, g.v);
    {
        temporary!(__tmp_4: N = ZeroInitialization::zero_init());
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %s\n".as_ptr() as *const libc::c_char,
            (*temporary!(
                __tmp_4,
                invoke_1(
                    &raw mut __tmp_4,
                    MemberFunctionPointer::new(Some(
                        Derived::own as unsafe fn(LvalueRef<Derived>, *mut N)
                    )),
                    LvalueRef::bind(&mut d),
                )
            ))
            .v,
            (*temporary!(__tmp_5, {
                temporary!(__tmp_6 = 3);
                invoke_2(
                    &raw mut __tmp_5,
                    MemberFunctionPointer::new(Some(
                        Base::text as unsafe fn(LvalueRef<Base>, *mut Vec<libc::c_char>, i32),
                    )),
                    LvalueRef::bind(&mut b),
                    RvalueRef::bind(&mut __tmp_6),
                )
            }))
            .as_ptr(),
        )
    };
    {
        temporary!(__tmp_8: Base = ZeroInitialization::zero_init());
        temporary!(__tmp_7: N = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*temporary!(__tmp_7, {
                temporary!(__tmp_8, Base::constructor_1(&raw mut __tmp_8));
                invoke_3(
                    &raw mut __tmp_7,
                    MemberFunctionPointer::new(Some(
                        Base::next as unsafe fn(RvalueRef<Base>, *mut N),
                    )),
                    RvalueRef::bind(&mut __tmp_8),
                )
            }))
            .v,
        )
    };
    let mut s: anon_4 = anon_4 {
        m: MemberFunctionPointer::new(Some(
            Base::make as unsafe fn(LvalueRef<Const<Base>>, *mut N, i32, LvalueRef<Const<N>>),
        )),
        v: v,
    };
    object!(h, N, |h| {
        temporary!(__tmp_11: N = ZeroInitialization::zero_init());
        temporary!(__tmp_10: N = ZeroInitialization::zero_init());
        temporary!(__tmp_9: N = ZeroInitialization::zero_init());
        {
            let __callee = s.m;
            temporary!(
                __tmp_9,
                N::constructor_1(
                    &raw mut __tmp_9,
                    (*temporary!(__tmp_10, {
                        let __callee = s.v;
                        temporary!(__tmp_11, N::constructor_1(&raw mut __tmp_11, 1));
                        __callee.call(
                            LvalueRef::bind(&mut d.__base_1),
                            &raw mut __tmp_10,
                            ParameterObject::bind(&mut __tmp_11),
                        )
                    }))
                    .v
                )
            );
            __callee.call(LvalueRef::bind(&b), h, 3, LvalueRef::bind(&mut __tmp_9))
        }
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, h.v);
    let mut bp: *mut Base = &mut d.__base_1 as *mut Base;
    let mut q: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, *mut N)>> =
        (MemberFunctionPointer::new(Some(Derived::own as unsafe fn(LvalueRef<Derived>, *mut N))))
            .convert::<unsafe fn(LvalueRef<Base>, *mut N)>(
            -((::std::mem::offset_of!(Derived, __base_1)) as isize),
        );
    object!(i, N, |i| q.call(LvalueRef::bind(&mut (*bp)), i,));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, i.v);
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_4 {
    pub m: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<Base>>, *mut N, i32, LvalueRef<Const<N>>)>,
    >,
    pub v: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, *mut N, ParameterObject<N>)>>,
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
