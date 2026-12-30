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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub k: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
        libc::printf(c"A%d ".as_ptr() as *const libc::c_char, (k));
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut A);
        libc::printf(c"~A%d ".as_ptr() as *const libc::c_char, ((*this).k));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Node {
    pub v: i32,
    pub next: SharedPtr<Node>,
    pub prev: WeakPtr<Node>,
}
impl Node {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).next).write(SharedPtr::default());
        (&raw mut (*this).prev).write(WeakPtr::default());
    }
}
impl Destructible for Node {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Node);
        libc::printf(c"~N%d ".as_ptr() as *const libc::c_char, ((*this).v));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).prev));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).next));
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
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub f: unsafe fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        f: |__this| unsafe { Base::f(LvalueRef::bind((__this.as_ptr() as *const Base))) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Base)).__vptr.get().f;
        __f(this)
    }
}
impl Polymorphic for Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Base);
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = (_a0.as_ptr() as *const Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        libc::printf(c"~Base ".as_ptr() as *const libc::c_char);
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
pub struct Der {
    pub __base: Base,
    pub x: i32,
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        f: |__this| unsafe {
            Der::f(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Base), Der, __base) as *const Der),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Base::f_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Der), __base) as *const Base),
        ))
    }
}
impl Upcast<Base> for Der {
    unsafe fn upcast(__p: *mut Der) -> *mut Base {
        (base_ptr!(__p, __base) as *mut Base)
    }
}
impl Downcast<Der> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut Der {
        (derived_ptr!(__p, Der, __base) as *mut Der)
    }
}
impl Polymorphic for Der {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Der) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Der {
    unsafe fn delete_virtual(__p: *mut Der) {
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Der {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Der);
        return (*this).x;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Der>>) {
        let _a0 = (_a0.as_ptr() as *const Der);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).x).write(5);
    }
}
impl Destructible for Der {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Der);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        libc::printf(c"~Der ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn by_0(p: ParameterObject<SharedPtr<A>>) {
    let p = (p.as_ptr() as *mut SharedPtr<A>);
    libc::printf(c"c%ld ".as_ptr() as *const libc::c_char, ((*p).use_count()));
}
pub unsafe fn mk_1(__return: *mut SharedPtr<A>, mut i: i32) {
    let mut p: SharedPtr<A> = SharedPtr::<A>::make((<LvalueRef<i32>>::bind(&mut i),));
    let _dtor_p = DestroyGuard::new(&raw mut p);
    __return.write(std::mem::take((&mut p)));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut p: SharedPtr<A> = SharedPtr::<A>::new(
            ({
                let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
                A::constructor_1(__p, 1);
                __p
            }),
        )
        .cast::<A>();
        let _dtor_p = DestroyGuard::new(&raw mut p);
        let mut q: SharedPtr<A> = (p).clone();
        let _dtor_q = DestroyGuard::new(&raw mut q);
        libc::printf(
            c"%ld %d ".as_ptr() as *const libc::c_char,
            ((p).use_count()),
            ((*(q).get()).k),
        );
        {
            temporary!(__tmp_0: SharedPtr<A> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_0 = (p).clone());
                by_0(ParameterObject::bind(&mut __tmp_0))
            })
        };
        {
            temporary!(__tmp_1: SharedPtr<A> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_1 = std::mem::take((&mut q)));
                by_0(ParameterObject::bind(&mut __tmp_1))
            })
        };
        libc::printf(
            c"%ld %d ".as_ptr() as *const libc::c_char,
            ((p).use_count()),
            (((q).is_null()) as i32),
        );
        {
            temporary!(__tmp_2: SharedPtr<A> = ZeroInitialization::zero_init());
            {
                let __p =
                    std::mem::take((&mut (*(temporary!(__tmp_2, mk_1(&raw mut __tmp_2, 2,))))));
                SharedPtr::assign((&mut p).bind_lvalue(), __p);
            }
        };
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*(p).get()).k));
        SharedPtr::assign((&mut p).bind_lvalue(), SharedPtr::default());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (!(p).is_null() as i32),
        );
        SharedPtr::assign(
            (&mut p).bind_lvalue(),
            SharedPtr::<A>::new(
                ({
                    let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
                    A::constructor_1(__p, 3);
                    __p
                }),
            )
            .cast::<A>(),
        );
        if !(p).is_null() {
            libc::printf(c"yes ".as_ptr() as *const libc::c_char);
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut a: SharedPtr<Node> = SharedPtr::<Node>::make((<RvalueRef<i32>>::bind(&mut (1)),));
        let _dtor_a = DestroyGuard::new(&raw mut a);
        {
            temporary!(__tmp_5: SharedPtr<Node> = ZeroInitialization::zero_init());
            match (
                (&mut (*(a).get()).next as *mut SharedPtr<Node>),
                (temporary!(__tmp_5 = SharedPtr::<Node>::make((<RvalueRef<i32>>::bind(&mut (2)),)))
                    as *mut SharedPtr<Node>),
            ) {
                (__tmp_3, __tmp_4) => {
                    let __p = std::mem::take((&mut (*__tmp_4)));
                    SharedPtr::assign((__tmp_3).bind_lvalue(), __p);
                }
            }
        };
        match ((&mut (*((*(a).get()).next).get()).prev as *mut WeakPtr<Node>),) {
            (__tmp_6,) => {
                (*__tmp_6) = (a).clone().cast::<Node>().downgrade();
            }
        };
        libc::printf(
            c"%ld %ld ".as_ptr() as *const libc::c_char,
            ((a).use_count()),
            (((*(a).get()).next).use_count()),
        );
        {
            let mut s: SharedPtr<Node> = ((*((*(a).get()).next).get()).prev).lock();
            let _dtor_s = DestroyGuard::new(&raw mut s);
            if !(s).is_null() {
                libc::printf(
                    c"%d %ld ".as_ptr() as *const libc::c_char,
                    ((*(s).get()).v),
                    ((s).use_count()),
                );
            }
        }
        let mut w: WeakPtr<Node> = (a).clone().cast::<Node>().downgrade();
        let _dtor_w = DestroyGuard::new(&raw mut w);
        {
            temporary!(__tmp_7: SharedPtr<Node> = ZeroInitialization::zero_init());
            {
                let __p = std::mem::take((&mut (*(temporary!(__tmp_7 = SharedPtr::default())))));
                SharedPtr::assign((&mut a).bind_lvalue(), __p);
            }
        };
        libc::printf(
            c"exp%d ".as_ptr() as *const libc::c_char,
            (((w).use_count() == 0) as i32),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut b: SharedPtr<Base> = {
            temporary!(__tmp_8: SharedPtr<Der> = ZeroInitialization::zero_init());
            (*(temporary!(__tmp_8 = SharedPtr::<Der>::make(())))).take_as::<Base>()
        };
        let _dtor_b = DestroyGuard::new(&raw mut b);
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (Base::f_virtual(LvalueRef::bind(&raw const (*((b).get()).cast_const())))),
        );
        let mut d: SharedPtr<Der> = (b).dynamic_cast::<Der>();
        let _dtor_d = DestroyGuard::new(&raw mut d);
        libc::printf(
            c"%d %ld ".as_ptr() as *const libc::c_char,
            ((*(d).get()).x),
            ((b).use_count()),
        );
        let mut s: SharedPtr<Der> = (b).alias(<Base as Downcast<Der>>::downcast((b).get()));
        let _dtor_s = DestroyGuard::new(&raw mut s);
        (*(s).get()).x = 9;
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (Base::f_virtual(LvalueRef::bind(&raw const (*((b).get()).cast_const())))),
        );
        let mut raw_: SharedPtr<Base> = SharedPtr::<Der>::new(
            ({
                let __p: *mut Der = Box::leak(Box::new(<Der>::zero_init()));
                Der::constructor_1(__p);
                __p
            }),
        )
        .cast::<Base>();
        let _dtor_raw_ = DestroyGuard::new(&raw mut raw_);
        {
            let __p = (raw_).clone();
            SharedPtr::assign((&mut b).bind_lvalue(), __p);
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(v, (CxxVector<SharedPtr<A>>), |v| Constructor::construct(
            (v),
            ()
        ));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (3)) {
                'for_body: {
                    {
                        temporary!(__tmp_9: SharedPtr<A> = ZeroInitialization::zero_init());
                        CxxVector::push_back(
                            (&mut v).bind_lvalue(),
                            (temporary!(
                                __tmp_9 = SharedPtr::<A>::make((<LvalueRef<i32>>::bind(&mut i),))
                            ))
                            .bind_rvalue(),
                        )
                    };
                }
                i.postfix_inc();
            }
        }
        object!(w, (CxxVector<SharedPtr<A>>), |w| Constructor::construct(
            (w),
            ((&mut v).bind_lvalue_const(),)
        ));
        libc::printf(
            c"%ld ".as_ptr() as *const libc::c_char,
            ((*(v).element((0_usize))).use_count()),
        );
        CxxVector::clear((&mut v).bind_lvalue());
        libc::printf(
            c"%ld ".as_ptr() as *const libc::c_char,
            ((*(w).element((1_usize))).use_count()),
        );
        {
            temporary!(__tmp_10: RandomAccessIterator<SharedPtr<A>> = ZeroInitialization::zero_init());
            CxxVector::erase(
                (&mut w).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (&raw mut __tmp_10),
                        ((&mut ((w).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        CxxVector::pop_back((&mut w).bind_lvalue());
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut u: UniquePtr<A> = UniquePtr::<A>::make((<RvalueRef<i32>>::bind(&mut (7)),));
        let _dtor_u = DestroyGuard::new(&raw mut u);
        let mut s: SharedPtr<A> = SharedPtr::<A>::new((u).release()).cast::<A>();
        let _dtor_s = DestroyGuard::new(&raw mut s);
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*(s).get()).k));
        let mut t: SharedPtr<A> = SharedPtr::default();
        let _dtor_t = DestroyGuard::new(&raw mut t);
        {
            let __p = (s).clone();
            SharedPtr::assign((&mut t).bind_lvalue(), __p);
        };
        std::mem::swap((&mut t), (&mut s));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((<A as Upcast<A>>::upcast((s).get()) == (t).get()) as i32),
        );
        let mut c: SharedPtr<A> = (s).clone().cast::<A>();
        let _dtor_c = DestroyGuard::new(&raw mut c);
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*(c).get()).k));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>,), OrphanRuleMarker> for A {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            A::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for Node {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Node::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Der {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Der::constructor_1(__p);
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for A {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            A::constructor_1(__p, (*args));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
