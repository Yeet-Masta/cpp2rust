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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub k: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
        printf!(b"A%d ", k);
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~A%d ", this.with(|__s| __s.k));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct Node {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub next: SharedPtr<Node>,
    #[offset(24)]
    #[byte_size(16)]
    pub prev: WeakPtr<Node>,
}
impl Node {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, next).write(SharedPtr::default());
        field!(this, prev).write(WeakPtr::default());
    }
}
impl Destructible for Node {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~N%d ", this.with(|__s| __s.v));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, prev)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, next)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub f: fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        f: |__this| Base::f(LvalueRef::bind(__this.const_cast())),
    };
    pub fn f_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Polymorphic for Base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        printf!(b"~Base ");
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
pub struct Der {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Base,
    #[offset(8)]
    pub x: i32,
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        f: |__this| {
            Der::f(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Der>(offset_of_field!(Der, __base)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Base::f_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Base> for Der {
    fn upcast(__p: Ptr<Der>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Der> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<Der> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Der>(offset_of_field!(Der, __base)))
    }
}
impl Polymorphic for Der {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Der>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Der {
    fn delete_virtual(__p: Ptr<Der>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Der {
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.x);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Der>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        field!(this, x).write(_a0.with(|__s| __s.x));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        field!(this, x).write(5);
    }
}
impl Destructible for Der {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        printf!(b"~Der ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn by_0(p: ParameterObject<SharedPtr<A>>) {
    let p = p.as_pointer();
    printf!(b"c%ld ", (*p.upgrade().deref()).use_count());
}
pub fn mk_1(__return: Ptr<SharedPtr<A>>, i: i32) {
    let i: Value<i32> = Rc::new(RefCell::new(i));
    let p: Value<SharedPtr<A>> = Rc::new(RefCell::new(SharedPtr::<A>::make((
        <LvalueRef<i32>>::bind(i.as_pointer()),
    ))));
    let _dtor_p = DestroyGuard::new(&p);
    __return.write(std::mem::take((&mut (*p.borrow_mut()))));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let p: Value<SharedPtr<A>> = Rc::new(RefCell::new(
            SharedPtr::<A>::new(
                ({
                    let __p = Ptr::alloc(<A>::zero_init());
                    A::constructor_1(__p.clone(), 1);
                    __p
                }),
            )
            .cast::<A>(),
        ));
        let _dtor_p = DestroyGuard::new(&p);
        let q: Value<SharedPtr<A>> = Rc::new(RefCell::new((*p.borrow()).clone()));
        let _dtor_q = DestroyGuard::new(&q);
        printf!(
            b"%ld %d ",
            (*p.borrow()).use_count(),
            ({ (*q.borrow()).get() }).with(|__s| __s.k)
        );
        {
            temporary!(__tmp_0: Value<SharedPtr<A> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new((*p.borrow()).clone())));
                by_0(ParameterObject::bind(__tmp_0.as_pointer()))
            })
        };
        {
            temporary!(__tmp_1: Value<SharedPtr<A> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(std::mem::take((&mut (*q.borrow_mut())))))
                );
                by_0(ParameterObject::bind(__tmp_1.as_pointer()))
            })
        };
        printf!(
            b"%ld %d ",
            { (*p.borrow()).use_count() },
            (((*q.borrow()).is_null()) as i32)
        );
        {
            temporary!(__tmp_2: Value<SharedPtr<A> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(__tmp_2, ({ mk_1(__tmp_2.as_pointer(), 2,) }))).with_mut(|__b0| {
                let __p = std::mem::take(__b0);
                SharedPtr::assign((p.as_pointer()).bind_lvalue(), __p);
            })
        };
        printf!(b"%d ", ({ (*p.borrow()).get() }).with(|__s| (__s).k));
        SharedPtr::assign((p.as_pointer()).bind_lvalue(), SharedPtr::default());
        printf!(b"%d ", (!(*p.borrow()).is_null() as i32));
        SharedPtr::assign(
            (p.as_pointer()).bind_lvalue(),
            SharedPtr::<A>::new(
                ({
                    let __p = Ptr::alloc(<A>::zero_init());
                    A::constructor_1(__p.clone(), 3);
                    __p
                }),
            )
            .cast::<A>(),
        );
        if !(*p.borrow()).is_null() {
            printf!(b"yes ");
        }
    }
    printf!(b"\n");
    {
        let a: Value<SharedPtr<Node>> = Rc::new(RefCell::new(SharedPtr::<Node>::make((
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        ))));
        let _dtor_a = DestroyGuard::new(&a);
        {
            temporary!(__tmp_5: Value<SharedPtr<Node> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                field_ptr!(({ (*a.borrow()).get() }), next),
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(SharedPtr::<Node>::make((
                        <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
                    ))))
                ),
            ) {
                (__tmp_3, __tmp_4) => __tmp_4.with_mut(|__b0| {
                    let __p = std::mem::take(__b0);
                    SharedPtr::assign(((__tmp_3).clone()).bind_lvalue(), __p);
                }),
            }
        };
        match (field_ptr!(
            ({ ((*({ (*a.borrow()).get() }).upgrade().deref()).next).get() }),
            prev
        ),)
        {
            (__tmp_6,) => {
                __tmp_6.write({ (*a.borrow()).clone().cast::<Node>().downgrade() });
            }
        };
        printf!(
            b"%ld %ld ",
            (*a.borrow()).use_count(),
            ((*({ (*a.borrow()).get() }).upgrade().deref()).next).use_count()
        );
        {
            let s: Value<SharedPtr<Node>> = Rc::new(RefCell::new(
                ((*({ ((*({ (*a.borrow()).get() }).upgrade().deref()).next).get() })
                    .upgrade()
                    .deref())
                .prev)
                    .lock(),
            ));
            let _dtor_s = DestroyGuard::new(&s);
            if !(*s.borrow()).is_null() {
                printf!(
                    b"%d %ld ",
                    ({ (*s.borrow()).get() }).with(|__s| __s.v),
                    (*s.borrow()).use_count()
                );
            }
        }
        let w: Value<WeakPtr<Node>> = Rc::new(RefCell::new(
            (*a.borrow()).clone().cast::<Node>().downgrade(),
        ));
        let _dtor_w = DestroyGuard::new(&w);
        {
            temporary!(__tmp_7: Value<SharedPtr<Node> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(__tmp_7 = Rc::new(RefCell::new(SharedPtr::default())))).with_mut(|__b0| {
                let __p = std::mem::take(__b0);
                SharedPtr::assign((a.as_pointer()).bind_lvalue(), __p);
            })
        };
        printf!(b"exp%d ", (((*w.borrow()).use_count() == 0) as i32));
    }
    printf!(b"\n");
    {
        let b: Value<SharedPtr<Base>> = Rc::new(RefCell::new({
            temporary!(__tmp_8: Value<SharedPtr<Der> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(__tmp_8 = Rc::new(RefCell::new(SharedPtr::<Der>::make(())))))
                .with_mut(|__v: &mut SharedPtr<Der>| __v.take_as::<Base>())
        }));
        let _dtor_b = DestroyGuard::new(&b);
        printf!(
            b"%d ",
            ({ Base::f_virtual(LvalueRef::bind(({ (*b.borrow()).get() })),) })
        );
        let d: Value<SharedPtr<Der>> = Rc::new(RefCell::new((*b.borrow()).dynamic_cast::<Der>()));
        let _dtor_d = DestroyGuard::new(&d);
        printf!(
            b"%d %ld ",
            ({ (*d.borrow()).get() }).with(|__s| __s.x),
            (*b.borrow()).use_count()
        );
        let s: Value<SharedPtr<Der>> = Rc::new(RefCell::new(
            (*b.borrow()).alias(<Base as Downcast<Der>>::downcast((*b.borrow()).get())),
        ));
        let _dtor_s = DestroyGuard::new(&s);
        field!(({ (*s.borrow()).get() }), x).write(9);
        printf!(
            b"%d ",
            ({ Base::f_virtual(LvalueRef::bind(({ (*b.borrow()).get() })),) })
        );
        let raw_: Value<SharedPtr<Base>> = Rc::new(RefCell::new(
            SharedPtr::<Der>::new(
                ({
                    let __p = Ptr::alloc(<Der>::zero_init());
                    Der::constructor_1(__p.clone());
                    __p
                }),
            )
            .cast::<Base>(),
        ));
        let _dtor_raw_ = DestroyGuard::new(&raw_);
        {
            let __p = (*raw_.borrow()).clone();
            SharedPtr::assign((b.as_pointer()).bind_lvalue(), __p);
        };
    }
    printf!(b"\n");
    {
        object!(v, (CxxVector<SharedPtr<A>>), |v| CxxVector::construct(
            (v.clone()),
            ()
        ));
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 3) {
                'for_body: {
                    {
                        temporary!(__tmp_9: Value<SharedPtr<A> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::push_back(
                            (v.as_pointer()).bind_lvalue(),
                            (temporary!(
                                __tmp_9 = Rc::new(RefCell::new(SharedPtr::<A>::make((
                                    <LvalueRef<i32>>::bind(i.as_pointer()),
                                ))))
                            ))
                            .bind_rvalue(),
                        )
                    };
                }
                (*i.borrow_mut()).postfix_inc();
            }
        }
        object!(w, (CxxVector<SharedPtr<A>>), |w| CxxVector::construct(
            (w.clone()),
            ((v.as_pointer()).bind_lvalue_const(),)
        ));
        printf!(
            b"%ld ",
            (*({ (*v.borrow()).element((0_usize)) }).upgrade().deref()).use_count()
        );
        CxxVector::clear((v.as_pointer()).bind_lvalue());
        printf!(
            b"%ld ",
            (*({ (*w.borrow()).element((1_usize)) }).upgrade().deref()).use_count()
        );
        {
            temporary!(__tmp_10: Value<RandomAccessIterator<SharedPtr<A>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase(
                (w.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (__tmp_10.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*w.borrow()).begin())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
            )
        };
        CxxVector::pop_back((w.as_pointer()).bind_lvalue());
    }
    printf!(b"\n");
    {
        let u: Value<UniquePtr<A>> = Rc::new(RefCell::new(UniquePtr::<A>::make((
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(7))).as_pointer()),
        ))));
        let _dtor_u = DestroyGuard::new(&u);
        let s: Value<SharedPtr<A>> = Rc::new(RefCell::new(
            SharedPtr::<A>::new((*u.borrow_mut()).release()).cast::<A>(),
        ));
        let _dtor_s = DestroyGuard::new(&s);
        printf!(b"%d ", ({ (*s.borrow()).get() }).with(|__s| __s.k));
        let t: Value<SharedPtr<A>> = Rc::new(RefCell::new(SharedPtr::default()));
        let _dtor_t = DestroyGuard::new(&t);
        {
            let __p = (*s.borrow()).clone();
            SharedPtr::assign((t.as_pointer()).bind_lvalue(), __p);
        };
        std::mem::swap((&mut (*t.borrow_mut())), (&mut (*s.borrow_mut())));
        printf!(
            b"%d ",
            ((<A as Upcast<A>>::upcast((*s.borrow()).get()) == (*t.borrow()).get()) as i32)
        );
        let c: Value<SharedPtr<A>> = Rc::new(RefCell::new((*s.borrow()).clone().cast::<A>()));
        let _dtor_c = DestroyGuard::new(&c);
        printf!(b"%d ", ({ (*c.borrow()).get() }).with(|__s| __s.k));
    }
    printf!(b"\n");
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>,), OrphanRuleMarker> for A {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            A::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for Node {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Node::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Der {
    fn construct_from(p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Der::constructor_1(__p.clone());
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for A {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            A::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
