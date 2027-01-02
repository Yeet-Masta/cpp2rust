extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct N {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub p: Ptr<i8>,
}
impl N {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, p).write(Ptr::alloc_array(
            (0..4_usize).map(|_| 0_i8).collect::<Box<[i8]>>(),
        ));
        elem!(field!(this, p).cloned(), 0).write(((('a' as i8) as i32) + v) as i8);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<N>>) {
        let o = o.const_cast();
        N::constructor_1(this.clone(), field!(o, v).read());
    }
}
impl Destructible for N {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, p).cloned().delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    pub k: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
    pub vmake: fn(LvalueRef<Base>, Ptr<N>, ParameterObject<N>),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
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
        vmake: |__this, __a0, __a1| Base::vmake(LvalueRef::bind(__this.as_pointer()), __a0, __a1),
    };
    pub fn vmake_virtual(this: LvalueRef<Base>, __a0: Ptr<N>, __a1: ParameterObject<N>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().vmake;
        __f(this, __a0, __a1)
    }
}
impl Base {
    fn delete_virtual(__p: Ptr<Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base {
    fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub fn make(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<N>,
        mut a: i32,
        o: LvalueRef<Const<N>>,
    ) {
        let this = this.const_cast();
        let o = o.const_cast();
        N::constructor_1(
            __return.clone(),
            { field!(this, k).read() + a } + { field!(o, v).read() },
        );
        return;
    }
    pub fn vmake(this: LvalueRef<Self>, __return: Ptr<N>, o: ParameterObject<N>) {
        let o = o.as_pointer();
        let this = this.as_pointer();
        N::constructor_1(__return.clone(), field!(o, v).read() + 1);
        return;
    }
    pub fn text(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, mut n: i32) {
        let this = this.as_pointer();
        __return.write(
            vec!['x' as i8; (n as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub fn next(this: RvalueRef<Self>, __return: Ptr<N>) {
        let this = this.as_pointer();
        N::constructor_1(__return.clone(), field!(this, k).read() + 9);
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, k).write(field!(_a0, k).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, k).write(1);
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Other {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Other_VTable>,
    #[offset(8)]
    pub pad: i64,
}
pub struct Other_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Other>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Other>),
    pub __destroy: fn(Ptr<Other>),
}
impl Other {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Other>(c"5Other"),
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
    };
}
impl Other {
    fn delete_virtual(__p: Ptr<Other>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Other {
    fn destroy_virtual(this: LvalueRef<Other>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Other {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Other>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
        field!(this, pad).write(field!(_a0, pad).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
        field!(this, pad).write(5_i64);
    }
}
impl Destructible for Other {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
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
#[byte_size(32)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Other,
    #[offset(16)]
    #[byte_size(16)]
    pub __base_1: Base,
}
impl Derived {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        vmake: |__this, __a0, __a1| {
            Derived::vmake(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<Derived>(offset_of_field!(Derived, __base_1)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn vmake_virtual(this: LvalueRef<Derived>, __a0: Ptr<N>, __a1: ParameterObject<N>) {
        Base::vmake_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1))),
            __a0,
            __a1,
        )
    }
}
impl Derived {
    fn delete_virtual(__p: Ptr<Derived>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Derived {
    fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub fn vmake(this: LvalueRef<Self>, __return: Ptr<N>, o: ParameterObject<N>) {
        let o = o.as_pointer();
        let this = this.as_pointer();
        N::constructor_1(__return.clone(), field!(o, v).read() + 2);
        return;
    }
    pub fn own(this: LvalueRef<Self>, __return: Ptr<N>) {
        let this = this.as_pointer();
        N::constructor_1(__return.clone(), 3);
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.const_cast();
        Other::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Base::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Derived::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_pointer();
        Other::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Base::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Derived::__VTABLE_1));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Other::constructor_1(field_ptr!(this, __base));
        Base::constructor_1(field_ptr!(this, __base_1));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Derived::__VTABLE_1));
    }
}
pub fn invoke_1(
    __return: Ptr<N>,
    mut f: MemberFunctionPointer<FnPtr<fn(LvalueRef<Derived>, Ptr<N>)>>,
    t: LvalueRef<Derived>,
) {
    let t = t.as_pointer();
    {
        f.call(LvalueRef::bind((t).clone()), __return.clone())
    };
    return;
}
pub fn invoke_2(
    __return: Ptr<Vec<i8>>,
    mut f: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, Ptr<Vec<i8>>, i32)>>,
    t: LvalueRef<Base>,
    a: RvalueRef<i32>,
) {
    let t = t.as_pointer();
    let a = a.as_pointer();
    {
        f.call(LvalueRef::bind((t).clone()), __return.clone(), a.read())
    };
    return;
}
pub fn invoke_3(
    __return: Ptr<N>,
    mut f: MemberFunctionPointer<FnPtr<fn(RvalueRef<Base>, Ptr<N>)>>,
    t: RvalueRef<Base>,
) {
    let t = t.as_pointer();
    {
        f.call(RvalueRef::bind((t).clone()), __return.clone())
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(b, Base::constructor_1());
    object!(d, Derived::constructor_1());
    (*d.borrow_mut()).__base_1.k = 4;
    let mut m: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<Const<Base>>, Ptr<N>, i32, LvalueRef<Const<N>>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<Const<Base>>, Ptr<N>, i32, LvalueRef<Const<N>>),
    >::new(Base::make));
    let mut v: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, Ptr<N>, ParameterObject<N>)>> =
        MemberFunctionPointer::new(
            FnPtr::<fn(LvalueRef<Base>, Ptr<N>, ParameterObject<N>)>::new(Base::vmake_virtual),
        );
    object!(a, N, |a| {
        temporary!(__tmp_0: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __callee = (m).clone();
            temporary!(__tmp_0, N::constructor_1(__tmp_0.as_pointer(), 3));
            __callee.call(
                LvalueRef::bind(b.as_pointer()),
                a.clone(),
                2,
                LvalueRef::bind(__tmp_0.as_pointer()),
            )
        }
    });
    object!(c, N, |c| ({
        m.call(
            LvalueRef::bind(field_ptr!(d.as_pointer(), __base_1)),
            c.clone(),
            1,
            LvalueRef::bind(a.as_pointer()),
        )
    }));
    printf!(
        b"%d %c %d\n",
        { (*a.borrow()).v },
        (elem!({ (*a.borrow()).p.clone() }, 0).read()) as i32,
        { (*c.borrow()).v }
    );
    object!(e, N, |e| {
        temporary!(__tmp_1: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __callee = (v).clone();
            temporary!(
                __tmp_1,
                N::constructor_2(__tmp_1.as_pointer(), LvalueRef::bind(a.as_pointer()))
            );
            __callee.call(
                LvalueRef::bind(b.as_pointer()),
                e.clone(),
                ParameterObject::bind(__tmp_1.as_pointer()),
            )
        }
    });
    object!(f, N, |f| {
        temporary!(__tmp_2: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __callee = (v).clone();
            temporary!(
                __tmp_2,
                N::constructor_2(__tmp_2.as_pointer(), LvalueRef::bind(a.as_pointer()))
            );
            __callee.call(
                LvalueRef::bind(field_ptr!(d.as_pointer(), __base_1)),
                f.clone(),
                ParameterObject::bind(__tmp_2.as_pointer()),
            )
        }
    });
    printf!(b"%d %d\n", { (*e.borrow()).v }, { (*f.borrow()).v });
    let mut dm: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<Const<Derived>>, Ptr<N>, i32, LvalueRef<Const<N>>)>,
    > = ((m).clone()).with_object(
        |__this: LvalueRef<Const<Derived>>| {
            LvalueRef::bind((__this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base_1)))
        },
        (offset_of_field!(Derived, __base_1)) as isize,
    );
    object!(g, N, |g| {
        temporary!(__tmp_3: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __callee = (dm).clone();
            temporary!(__tmp_3, N::constructor_1(__tmp_3.as_pointer(), 0));
            __callee.call(
                LvalueRef::bind(d.as_pointer()),
                g.clone(),
                1,
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        }
    });
    printf!(b"%d\n", { (*g.borrow()).v });
    {
        temporary!(__tmp_4: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %s\n",
            field!(
                temporary!(__tmp_4, {
                    invoke_1(
                        __tmp_4.as_pointer(),
                        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Derived>, Ptr<N>)>::new(
                            Derived::own,
                        )),
                        LvalueRef::bind(d.as_pointer()),
                    )
                }),
                v
            )
            .read(),
            temporary!(__tmp_5, {
                temporary!(__tmp_6 = Rc::new(RefCell::new(3)));
                invoke_2(
                    __tmp_5.as_pointer(),
                    MemberFunctionPointer::new(
                        FnPtr::<fn(LvalueRef<Base>, Ptr<Vec<i8>>, i32)>::new(Base::text),
                    ),
                    LvalueRef::bind(b.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
            .decay()
        )
    };
    {
        temporary!(__tmp_8: Value<Base > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            field!(
                temporary!(__tmp_7, {
                    temporary!(__tmp_8, Base::constructor_1(__tmp_8.as_pointer()));
                    invoke_3(
                        __tmp_7.as_pointer(),
                        MemberFunctionPointer::new(FnPtr::<fn(RvalueRef<Base>, Ptr<N>)>::new(
                            Base::next,
                        )),
                        RvalueRef::bind(__tmp_8.as_pointer()),
                    )
                }),
                v
            )
            .read()
        )
    };
    let mut s: anon_4 = anon_4 {
        m: MemberFunctionPointer::new(FnPtr::<
            fn(LvalueRef<Const<Base>>, Ptr<N>, i32, LvalueRef<Const<N>>),
        >::new(Base::make)),
        v: (v).clone(),
    };
    object!(h, N, |h| {
        temporary!(__tmp_11: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __callee = s.m.clone();
            temporary!(
                __tmp_9,
                N::constructor_1(
                    __tmp_9.as_pointer(),
                    field!(
                        temporary!(__tmp_10, {
                            let __callee = s.v.clone();
                            temporary!(__tmp_11, N::constructor_1(__tmp_11.as_pointer(), 1));
                            __callee.call(
                                LvalueRef::bind(field_ptr!(d.as_pointer(), __base_1)),
                                __tmp_10.as_pointer(),
                                ParameterObject::bind(__tmp_11.as_pointer()),
                            )
                        }),
                        v
                    )
                    .read()
                )
            );
            __callee.call(
                LvalueRef::bind(b.as_pointer()),
                h.clone(),
                3,
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        }
    });
    printf!(b"%d\n", { (*h.borrow()).v });
    let mut bp: Ptr<Base> = field_ptr!(d.as_pointer(), __base_1);
    let mut q: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, Ptr<N>)>> =
        (MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Derived>, Ptr<N>)>::new(Derived::own)))
            .with_object(
                |__this: LvalueRef<Base>| {
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<Derived>(offset_of_field!(Derived, __base_1)),
                    )
                },
                -((offset_of_field!(Derived, __base_1)) as isize),
            );
    object!(i, N, |i| ({
        q.call(LvalueRef::bind((bp).clone()), i.clone())
    }));
    printf!(b"%d\n", { (*i.borrow()).v });
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct anon_4 {
    #[offset(0)]
    #[byte_size(16)]
    pub m:
        MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Base>>, Ptr<N>, i32, LvalueRef<Const<N>>)>>,
    #[offset(16)]
    #[byte_size(16)]
    pub v: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, Ptr<N>, ParameterObject<N>)>>,
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
