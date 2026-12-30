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
    pub __vptr: VPtr<A_VTable>,
    pub k: i32,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut A, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut A),
    pub who: unsafe fn(LvalueRef<Const<A>>, *mut Vec<libc::c_char>),
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        who: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn who_virtual(this: LvalueRef<Const<A>>, __a0: *mut Vec<libc::c_char>) {
        let __f = (*(this.as_ptr() as *const A)).__vptr.get().who;
        __f(this, __a0)
    }
}
impl Polymorphic for A {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut A) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl A {
    unsafe fn delete_virtual(__p: *mut A) {
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl A {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        let _a0 = (_a0.as_ptr() as *const A);
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).k).write(1);
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut A);
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        libc::printf(c"~A ".as_ptr() as *const libc::c_char);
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
pub struct B {
    pub __base: A,
    pub s: Vec<libc::c_char>,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, B, __base) as *mut B);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (base_ptr!(__p, __base) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, B, __base) as *mut B);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        who: |__this, __a0| unsafe {
            B::who(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const A), B, __base) as *const B),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn who_virtual(this: LvalueRef<Const<B>>, __a0: *mut Vec<libc::c_char>) {
        A::who_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const B), __base) as *const A)),
            __a0,
        )
    }
}
impl Upcast<A> for B {
    unsafe fn upcast(__p: *mut B) -> *mut A {
        (base_ptr!(__p, __base) as *mut A)
    }
}
impl Downcast<B> for A {
    unsafe fn downcast(__p: *mut A) -> *mut B {
        (derived_ptr!(__p, B, __base) as *mut B)
    }
}
impl Polymorphic for B {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut B) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        A::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).s).write((*s).clone());
    }
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const B);
        __return.write({
            let mut __s =
                ::std::slice::from_raw_parts((c"B".as_ptr()), libc::strlen((c"B".as_ptr())))
                    .to_vec();
            __s.extend_from_slice((&(*this).s));
            __s
        });
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).s).write(((*_a0).s).clone());
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut B);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        libc::printf(
            c"~B(%s) ".as_ptr() as *const libc::c_char,
            (((*this).s).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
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
    pub __base: A,
    pub n: i32,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, C, __base) as *mut C);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (base_ptr!(__p, __base) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, C, __base) as *mut C);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        who: |__this, __a0| unsafe {
            C::who(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const A), C, __base) as *const C),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn who_virtual(this: LvalueRef<Const<C>>, __a0: *mut Vec<libc::c_char>) {
        A::who_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const C), __base) as *const A)),
            __a0,
        )
    }
}
impl Upcast<A> for C {
    unsafe fn upcast(__p: *mut C) -> *mut A {
        (base_ptr!(__p, __base) as *mut A)
    }
}
impl Downcast<C> for A {
    unsafe fn downcast(__p: *mut A) -> *mut C {
        (derived_ptr!(__p, C, __base) as *mut C)
    }
}
impl Polymorphic for C {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut C) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl C {
    unsafe fn delete_virtual(__p: *mut C) {
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        A::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const C);
        __return.write({
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s =
                    ::std::slice::from_raw_parts((c"C".as_ptr()), libc::strlen((c"C".as_ptr())))
                        .to_vec();
                __s.extend_from_slice(
                    (&(*temporary!(
                        __tmp_0 = ((*this).n)
                            .format_into(&mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as libc::c_char)
                            .chain([0])
                            .collect::<Vec<_>>()
                    ))),
                );
                __s
            }
        });
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        let _a0 = (_a0.as_ptr() as *const C);
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<C>) {
        let _a0 = (_a0.as_ptr() as *mut C);
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
}
pub unsafe fn make_0(__return: *mut UniquePtr<A>, mut i: i32) {
    if (((i) % (2)) != 0) {
        __return.write({
            temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: UniquePtr<B> = ZeroInitialization::zero_init());
            (*(temporary!(
                __tmp_1 = UniquePtr::<B>::make((<RvalueRef<Vec<libc::c_char>>>::bind(temporary!(
                    __tmp_2 = (i)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as libc::c_char)
                        .chain([0])
                        .collect::<Vec<_>>()
                )),))
            )))
            .take_as::<A>()
        });
        return;
    }
    __return.write({
        temporary!(__tmp_3: UniquePtr<C> = ZeroInitialization::zero_init());
        (*(temporary!(__tmp_3 = UniquePtr::<C>::make((<LvalueRef<i32>>::bind(&mut i),)))))
            .take_as::<A>()
    });
    return;
}
pub unsafe fn use_1(a: LvalueRef<Const<A>>) {
    let a = (a.as_ptr() as *const A);
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s ".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_4,
                A::who_virtual(LvalueRef::bind(&raw const (*a)), &raw mut __tmp_4,)
            ))
            .as_ptr()),
        )
    };
}
pub unsafe fn take_2(a: ParameterObject<UniquePtr<A>>) {
    let a = (a.as_ptr() as *mut UniquePtr<A>);
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"t:%s ".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_5,
                A::who_virtual(
                    LvalueRef::bind(&raw const (*((*a).get()).cast_const())),
                    &raw mut __tmp_5,
                )
            ))
            .as_ptr()),
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<UniquePtr<A>>), |v| Constructor::construct(
        (v),
        ()
    ));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    temporary!(__tmp_6: UniquePtr<A> = ZeroInitialization::zero_init());
                    CxxVector::push_back(
                        (&mut v).bind_lvalue(),
                        (temporary!(__tmp_6, make_0(&raw mut __tmp_6, i,))).bind_rvalue(),
                    )
                };
            }
            i.postfix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<UniquePtr<A>> = (v).begin();
        let mut __end1: RandomAccessIterator<UniquePtr<A>> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut UniquePtr<A> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut UniquePtr<A>));
            use_1(LvalueRef::bind(&(*(*p).get())));
            (*(*p).get()).k.postfix_inc();
        }
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*(*(v).element((0_usize))).get()).k),
    );
    let mut p: UniquePtr<A> = UniquePtr::new(
        (base_ptr!(
            {
                let __p: *mut B = Box::leak(Box::new(<B>::zero_init()));
                {
                    temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    B::constructor_1(
                        __p,
                        ParameterObject::bind(temporary!(
                            __tmp_7 = std::slice::from_raw_parts(
                                (c"x".as_ptr()),
                                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                    )
                };
                __p
            },
            __base
        ) as *mut A),
    );
    let _dtor_p = DestroyGuard::new(&raw mut p);
    {
        temporary!(__tmp_8: UniquePtr<C> = ZeroInitialization::zero_init());
        {
            let __p = <C as Upcast<A>>::upcast(
                (*(temporary!(
                    __tmp_8 = UniquePtr::<C>::make((<RvalueRef<i32>>::bind(&mut (7)),))
                )))
                .release(),
            );
            UniquePtr::reset((&mut p).bind_lvalue(), __p);
        }
    };
    use_1(LvalueRef::bind(&(*(p).get())));
    UniquePtr::reset(
        (&mut p).bind_lvalue(),
        (base_ptr!(
            {
                let __p: *mut B = Box::leak(Box::new(<B>::zero_init()));
                {
                    temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    B::constructor_1(
                        __p,
                        ParameterObject::bind(temporary!(
                            __tmp_9 = std::slice::from_raw_parts(
                                (c"y".as_ptr()),
                                (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                    )
                };
                __p
            },
            __base
        ) as *mut A),
    );
    use_1(LvalueRef::bind(&(*(p).get())));
    {
        temporary!(__tmp_10: UniquePtr<A> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_10 = (p).take());
            take_2(ParameterObject::bind(&mut __tmp_10))
        })
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((p).is_null()) as i32),
    );
    let mut b: UniquePtr<B> = UniquePtr::<B>::make((
        (c"z".as_ptr().cast::<[libc::c_char; 2]>() as *const [libc::c_char; 2]),
    ));
    let _dtor_b = DestroyGuard::new(&raw mut b);
    let mut raw_: *mut A = (base_ptr!((b).get(), __base) as *mut A);
    use_1(LvalueRef::bind(&(*raw_)));
    let mut up: UniquePtr<A> = (b).take_as::<A>();
    let _dtor_up = DestroyGuard::new(&raw mut up);
    use_1(LvalueRef::bind(&(*(up).get())));
    let mut rel: *mut A = (up).release();
    {
        let __p = rel;
        if !__p.is_null() {
            let __p = (__p as *mut A);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    CxxVector::clear((&mut v).bind_lvalue());
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Vec<libc::c_char>>,), OrphanRuleMarker> for B {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Vec<libc::c_char>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
                B::constructor_1(
                    __p,
                    ParameterObject::bind(temporary!(
                        __tmp_11 = std::mem::replace((&mut (*args)), vec![0])
                    )),
                )
            };
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<i32>,), OrphanRuleMarker> for C {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            C::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for C {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            C::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(*const [libc::c_char; 2],), OrphanRuleMarker> for B {
    unsafe fn construct_from(p: *mut Self, __args: (*const [libc::c_char; 2],)) {
        let (args,) = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
                B::constructor_1(
                    __p,
                    ParameterObject::bind(temporary!(
                        __tmp_12 = {
                            let mut __tmp_13 = { (*args).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_13),
                                (0..).take_while(|&i| *(__tmp_13).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                )
            };
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
