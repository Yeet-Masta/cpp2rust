extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<A_VTable>,
    #[offset(8)]
    pub k: i32,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<A>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<A>),
    pub who: fn(LvalueRef<Const<A>>, Ptr<Vec<i8>>),
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        who: |__this, __a0| pure_virtual_call(),
    };
    pub fn who_virtual(this: LvalueRef<Const<A>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().who;
        __f(this, __a0)
    }
}
impl Polymorphic for A {
    fn dynamic_cast<__D: 'static>(__p: Ptr<A>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl A {
    fn delete_virtual(__p: Ptr<A>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl A {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, k).write(_a0.with(|__s| __s.k));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, k).write(1);
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        printf!(b"~A ");
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(48)]
pub struct B {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: A,
    #[offset(16)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        who: |__this, __a0| {
            B::who(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<B>(offset_of_field!(B, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn who_virtual(this: LvalueRef<Const<B>>, __a0: Ptr<Vec<i8>>) {
        A::who_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<A> for B {
    fn upcast(__p: Ptr<B>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<B> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<B> {
        (__p).map_non_null(|__p| __p.derived_ptr::<B>(offset_of_field!(B, __base)))
    }
}
impl Polymorphic for B {
    fn dynamic_cast<__D: 'static>(__p: Ptr<B>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        A::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, s).write((*s.upgrade().deref()).clone());
    }
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __s = (Ptr::<i8>::from_string_literal(b"B")).to_c_bytes();
            __s.extend_from_slice((&(*this.upgrade().deref()).s));
            __s
        });
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, s).write(((*_a0.upgrade().deref()).s).clone());
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        printf!(b"~B(%s) ", (field_ref!(this, s).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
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
#[byte_size(16)]
pub struct C {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: A,
    #[offset(12)]
    pub n: i32,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        who: |__this, __a0| {
            C::who(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<C>(offset_of_field!(C, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn who_virtual(this: LvalueRef<Const<C>>, __a0: Ptr<Vec<i8>>) {
        A::who_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<A> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<C> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<C> {
        (__p).map_non_null(|__p| __p.derived_ptr::<C>(offset_of_field!(C, __base)))
    }
}
impl Polymorphic for C {
    fn dynamic_cast<__D: 'static>(__p: Ptr<C>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl C {
    fn delete_virtual(__p: Ptr<C>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl C {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        A::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, n).write(n);
    }
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"C" ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_0 = Rc::new(RefCell::new((this .with(|__s| __s . n ) ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) )); __s} } ) ;
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, n).write(_a0.with(|__s| __s.n));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
}
pub fn make_0(__return: Ptr<UniquePtr<A>>, i: i32) {
    let i: Value<i32> = Rc::new(RefCell::new(i));
    if (((*i.borrow()) % 2) != 0) {
        __return .write ( { temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_1: Value<UniquePtr<B> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(temporary!(__tmp_1 = Rc::new(RefCell::new(UniquePtr::<B >::make((<RvalueRef<Vec<i8> >>::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(({ (*i.borrow())  }).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) ),)) ))) ).with_mut(|__v: &mut UniquePtr<B>| __v.take_as::<A >()) } ) ;
        return;
    }
    __return .write ( { temporary!(__tmp_3: Value<UniquePtr<C> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(temporary!(__tmp_3 = Rc::new(RefCell::new(UniquePtr::<C >::make((<LvalueRef<i32 >>::bind(i .as_pointer() ),)) ))) ).with_mut(|__v: &mut UniquePtr<C>| __v.take_as::<A >()) } ) ;
    return;
}
pub fn use_1(a: LvalueRef<Const<A>>) {
    let a = a.const_cast();
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s ",
            (temporary!(
                __tmp_4,
                ({ A::who_virtual(LvalueRef::bind((a).clone()), __tmp_4.as_pointer(),) })
            )
            .decay())
        )
    };
}
pub fn take_2(a: ParameterObject<UniquePtr<A>>) {
    let a = a.as_pointer();
    {
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"t:%s ",
            (temporary!(
                __tmp_5,
                ({
                    A::who_virtual(
                        LvalueRef::bind(({ (*a.upgrade().deref()).get() })),
                        __tmp_5.as_pointer(),
                    )
                })
            )
            .decay())
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<UniquePtr<A>>), |v| CxxVector::construct(
        (v),
        ()
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    temporary!(__tmp_6: Value<UniquePtr<A> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back(
                        (&mut v),
                        (temporary!(__tmp_6, ({ make_0(__tmp_6.as_pointer(), i,) }))).bind_rvalue(),
                    )
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<UniquePtr<A>>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<UniquePtr<A>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<UniquePtr<A>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            ({ use_1(LvalueRef::bind(({ (*p.upgrade().deref()).get() }))) });
            field!(({ (*p.upgrade().deref()).get() }), k).with_mut(|__v| __v.postfix_inc());
        }
    }
    printf!(
        b"%d\n",
        ({ (*(v).element((0_usize)).upgrade().deref()).get() }).with(|__s| __s.k)
    );
    let p : Value<UniquePtr<A> > = Rc::new(RefCell::new(UniquePtr::new((({ let __p = Ptr::alloc(<B >::zero_init()); { temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));B::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_7 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) )) )) ;
    let _dtor_p = DestroyGuard::new(&p);
    {
        temporary!(__tmp_8: Value<UniquePtr<C> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = <C as Upcast<A>>::upcast(
                (temporary!(
                    __tmp_8 = Rc::new(RefCell::new(UniquePtr::<C>::make((
                        <RvalueRef<i32>>::bind((Rc::new(RefCell::new(7))).as_pointer()),
                    ))))
                ))
                .with_mut(|__v: &mut UniquePtr<C>| __v.release()),
            );
            UniquePtr::reset((p.as_pointer()).bind_lvalue(), __p);
        }
    };
    ({ use_1(LvalueRef::bind(({ (*p.borrow()).get() }))) });
    UniquePtr::reset((p .as_pointer() ).bind_lvalue(), (({ let __p = Ptr::alloc(<B >::zero_init()); { temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));B::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_9 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"y" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) )) ;
    ({ use_1(LvalueRef::bind(({ (*p.borrow()).get() }))) });
    {
        temporary!(__tmp_10: Value<UniquePtr<A> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_10 = Rc::new(RefCell::new((*p.borrow_mut()).take())));
            take_2(ParameterObject::bind(__tmp_10.as_pointer()))
        })
    };
    printf!(b"%d\n", (((*p.borrow()).is_null()) as i32));
    let b: Value<UniquePtr<B>> = Rc::new(RefCell::new(UniquePtr::<B>::make((
        Ptr::<i8>::from_string_literal(b"z"),
    ))));
    let _dtor_b = DestroyGuard::new(&b);
    let mut raw_: Ptr<A> = ({ (*b.borrow()).get() }).map_non_null(|__p| field_ptr!(__p, __base));
    ({ use_1(LvalueRef::bind((raw_).clone())) });
    let up: Value<UniquePtr<A>> = Rc::new(RefCell::new((*b.borrow_mut()).take_as::<A>()));
    let _dtor_up = DestroyGuard::new(&up);
    ({ use_1(LvalueRef::bind(({ (*up.borrow()).get() }))) });
    let mut rel: Ptr<A> = ({ (*up.borrow_mut()).release() });
    {
        let __p = (rel).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    printf!(b"\n");
    CxxVector::clear((&mut v));
    printf!(b"\n");
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Vec<i8>>,), OrphanRuleMarker> for B {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Vec<i8>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            {
                temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                B::constructor_1(
                    __p.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_11 = Rc::new(RefCell::new(
                            args.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                        ))
                    )),
                )
            };
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<i32>,), OrphanRuleMarker> for C {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            C::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for C {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            C::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(Ptr<i8>,), OrphanRuleMarker> for B {
    fn construct_from(p: Ptr<Self>, __args: (Ptr<i8>,)) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            {
                temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                B::constructor_1(
                    __p.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_12 = Rc::new(RefCell::new({
                            let mut __bytes = (args).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
