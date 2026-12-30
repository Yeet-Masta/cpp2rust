extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct W {
    #[offset(0)]
    #[byte_size(8)]
    p: UniquePtr<W_I>,
}
impl W {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, p).write(UniquePtr::new((Ptr::alloc(W_I { v: v }))));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        field!(this, p).write(field!(_a0, p).with_mut(|__v: &mut UniquePtr<W_I>| __v.take()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
struct W_I {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for W_I {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~I%d ", this.with(|__s| __s.v));
    }
}
impl W {}
impl Destructible for W {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, p)));
    }
}
impl W {}
impl W {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return if !((*this.upgrade().deref()).p).is_null() {
            ({ ((*this.upgrade().deref()).p).get() }).with(|__s| __s.v)
        } else {
            -1_i32
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    pub k: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub l: UniquePtr<T>,
    #[offset(16)]
    #[byte_size(8)]
    pub r: UniquePtr<T>,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
        field!(this, l).write(UniquePtr::default());
        field!(this, r).write(UniquePtr::default());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<T>) {
        let _a0 = _a0.as_pointer();
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
        field!(this, l).write(field!(_a0, l).with_mut(|__v: &mut UniquePtr<T>| __v.take()));
        field!(this, r).write(field!(_a0, r).with_mut(|__v: &mut UniquePtr<T>| __v.take()));
    }
}
pub fn ins_0(t: LvalueRef<UniquePtr<T>>, k: i32) {
    let t = t.as_pointer();
    let k: Value<i32> = Rc::new(RefCell::new(k));
    if !(!(*t.upgrade().deref()).is_null()) {
        {
            temporary!(__tmp_0: Value<UniquePtr<T> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __p = (temporary!(
                    __tmp_0 = Rc::new(RefCell::new(UniquePtr::<T>::make((
                        <LvalueRef<i32>>::bind(k.as_pointer()),
                    ))))
                ))
                .with_mut(|__v: &mut UniquePtr<T>| __v.release());
                UniquePtr::reset(((t).clone()).bind_lvalue(), __p);
            }
        };
    } else if ({ (*k.borrow()) } < { ({ (*t.upgrade().deref()).get() }).with(|__s| __s.k) }) {
        ({
            ins_0(
                LvalueRef::bind(field_ptr!(({ (*t.upgrade().deref()).get() }), l)),
                { (*k.borrow()) },
            )
        });
    } else {
        ({
            ins_0(
                LvalueRef::bind(field_ptr!(({ (*t.upgrade().deref()).get() }), r)),
                { (*k.borrow()) },
            )
        });
    }
}
pub fn sum_1(mut t: Ptr<T>) -> i32 {
    return if !(t).is_null() {
        ({ ({ t.with(|__s| __s.k) } + { ({ sum_1(({ ((*t.upgrade().deref()).l).get() })) }) }) }
            + { ({ sum_1(({ ((*t.upgrade().deref()).r).get() })) }) })
    } else {
        0
    };
}
pub fn walk_2(t: LvalueRef<Const<UniquePtr<T>>>) {
    let t = t.const_cast();
    if !(*t.upgrade().deref()).is_null() {
        ({
            walk_2(LvalueRef::bind(field_ptr!(
                ({ (*t.upgrade().deref()).get() }),
                l
            )))
        });
        printf!(b"%d ", ({ (*t.upgrade().deref()).get() }).with(|__s| __s.k));
        ({
            walk_2(LvalueRef::bind(field_ptr!(
                ({ (*t.upgrade().deref()).get() }),
                r
            )))
        });
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Obs {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Obs_VTable>,
}
pub struct Obs_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Obs>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Obs>),
    pub on: fn(LvalueRef<Obs>, i32),
}
impl Obs {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<Obs>(c"3Obs"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        on: |__this, __a0| pure_virtual_call(),
    };
    pub fn on_virtual(this: LvalueRef<Obs>, __a0: i32) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().on;
        __f(this, __a0)
    }
}
impl Polymorphic for Obs {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Obs>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Obs {
    fn delete_virtual(__p: Ptr<Obs>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Obs {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Obs>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
}
impl Destructible for Obs {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Sub {
    #[offset(0)]
    #[byte_size(24)]
    pub o: CxxVector<WeakPtr<Obs>>,
}
impl Sub {
    pub fn fire(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            let __begin1: Value<RandomAccessIterator<WeakPtr<Obs>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).o).begin()));
            let __end1: Value<RandomAccessIterator<WeakPtr<Obs>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).o).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let w: Ptr<WeakPtr<Obs>> =
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                {
                    let s: Value<SharedPtr<Obs>> =
                        Rc::new(RefCell::new((*w.upgrade().deref()).lock()));
                    let _dtor_s = DestroyGuard::new(&s);
                    if !(*s.borrow()).is_null() {
                        ({ Obs::on_virtual(LvalueRef::bind(({ (*s.borrow()).get() })), x) });
                    } else {
                        printf!(b"gone ");
                    }
                }
            }
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Sub>>) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            (field_ptr!(this, o)),
            ((field_ptr!(_a0, o)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Sub>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, o)), ((field_ptr!(_a0, o)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, o)), ());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(48)]
pub struct P {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Obs,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
    #[offset(40)]
    pub t: i32,
}
impl P {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<P>(offset_of_field!(P, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<P>(offset_of_field!(P, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        on: |__this, __a0| {
            P::on(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<P>(offset_of_field!(P, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn on_virtual(this: LvalueRef<P>, __a0: i32) {
        Obs::on_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Obs> for P {
    fn upcast(__p: Ptr<P>) -> Ptr<Obs> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<P> for Obs {
    fn downcast(__p: Ptr<Obs>) -> Ptr<P> {
        (__p).map_non_null(|__p| __p.derived_ptr::<P>(offset_of_field!(P, __base)))
    }
}
impl Polymorphic for P {
    fn dynamic_cast<__D: 'static>(__p: Ptr<P>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl P {
    fn delete_virtual(__p: Ptr<P>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl P {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        Obs::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, n).write((*n.upgrade().deref()).clone());
        field!(this, t).write(0);
    }
    pub fn on(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            field!(this, t).with_mut(|__v| *__v = *__v + x)
        };
        printf!(
            b"%s%d ",
            (field_ref!(this, n).decay()),
            this.with(|__s| __s.t)
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<P>>) {
        let _a0 = _a0.const_cast();
        Obs::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, n).write(((*_a0.upgrade().deref()).n).clone());
        field!(this, t).write(_a0.with(|__s| __s.t));
    }
}
impl Destructible for P {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        printf!(b"~P%s ", (field_ref!(this, n).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct L {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: UniquePtr<L>,
}
impl L {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<L>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
        field!(this, next).write(field!(_a0, next).with_mut(|__v: &mut UniquePtr<L>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(0_i32);
        field!(this, next).write(UniquePtr::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct S {
    #[offset(0)]
    #[byte_size(16)]
    pub s: SharedPtr<Vec<i8>>,
    #[offset(16)]
    pub n: i32,
}
impl S {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__b0| std::mem::take(__b0)));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(SharedPtr::default());
        field!(this, n).write(0_i32);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, W::constructor_1(3));
        object!(b, W::constructor_2(RvalueRef::bind(a.as_pointer())));
        printf!(
            b"%d %d ",
            ({ W::get(LvalueRef::bind(a.as_pointer()),) }),
            ({ W::get(LvalueRef::bind(b.as_pointer()),) })
        );
    }
    printf!(b"\n");
    {
        let t: Value<UniquePtr<T>> = Rc::new(RefCell::new(UniquePtr::default()));
        let _dtor_t = DestroyGuard::new(&t);
        {
            temporary!(__tmp_2: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_1: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range1: Ptr<CxxInitializerList<i32>> = temporary!(
                __tmp_1 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_2 = Rc::new(RefCell::new(Box::<[_]>::from([5, 2, 8, 1, 9,])))
                    )
                    .decay()),
                    5
                )))
            );
            let __begin1: Value<Ptr<i32>> =
                Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).begin() })));
            let __end1: Value<Ptr<i32>> =
                Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).end() })));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut k: i32 = ((*__begin1.borrow()).read());
                ({ ins_0(LvalueRef::bind(t.as_pointer()), k) });
            }
        }
        ({ walk_2(LvalueRef::bind(t.as_pointer())) });
        printf!(b"%d ", ({ sum_1(({ (*t.borrow()).get() }),) }));
        let x: Value<UniquePtr<T>> = Rc::new(RefCell::new(
            field!(({ (*t.borrow()).get() }), l).with_mut(|__v: &mut UniquePtr<T>| __v.take()),
        ));
        let _dtor_x = DestroyGuard::new(&x);
        printf!(b"%d", ({ sum_1(({ (*t.borrow()).get() }),) }));
    }
    printf!(b"\n");
    {
        object!(s, Sub::constructor_1());
        let a: Value<SharedPtr<P>> = Rc::new(RefCell::new(SharedPtr::<P>::make((
            Ptr::<i8>::from_string_literal(b"a"),
        ))));
        let _dtor_a = DestroyGuard::new(&a);
        {
            temporary!(__tmp_3: Value<WeakPtr<Obs> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(s.as_pointer(), o)).bind_lvalue(),
                (temporary!(
                    __tmp_3 = Rc::new(RefCell::new(
                        (*a.borrow()).clone().cast::<Obs>().downgrade()
                    ))
                ))
                .bind_rvalue(),
            )
        };
        {
            let b: Value<SharedPtr<P>> = Rc::new(RefCell::new(SharedPtr::<P>::make((
                Ptr::<i8>::from_string_literal(b"b"),
            ))));
            let _dtor_b = DestroyGuard::new(&b);
            {
                temporary!(__tmp_4: Value<WeakPtr<Obs> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back(
                    (field_ptr!(s.as_pointer(), o)).bind_lvalue(),
                    (temporary!(
                        __tmp_4 = Rc::new(RefCell::new(
                            (*b.borrow()).clone().cast::<Obs>().downgrade()
                        ))
                    ))
                    .bind_rvalue(),
                )
            };
            ({ Sub::fire(LvalueRef::bind(s.as_pointer()), 1) });
        }
        ({ Sub::fire(LvalueRef::bind(s.as_pointer()), 2) });
    }
    printf!(b"\n");
    {
        let h: Value<UniquePtr<L>> = Rc::new(RefCell::new(UniquePtr::default()));
        let _dtor_h = DestroyGuard::new(&h);
        {
            let mut i: i32 = 0;
            'loop_: while (i < 3) {
                'for_body: {
                    let n: Value<UniquePtr<L>> = Rc::new(RefCell::new(UniquePtr::<L>::make(())));
                    let _dtor_n = DestroyGuard::new(&n);
                    field!(({ (*n.borrow()).get() }), v).write(i);
                    match (field_ptr!(({ (*n.borrow()).get() }), next),) {
                        (__tmp_5,) => {
                            let __p = (*h.borrow_mut()).release();
                            UniquePtr::reset(((__tmp_5).clone()).bind_lvalue(), __p);
                        }
                    };
                    {
                        let __p = (*n.borrow_mut()).release();
                        UniquePtr::reset((h.as_pointer()).bind_lvalue(), __p);
                    };
                }
                i.postfix_inc();
            }
        }
        {
            let mut p: Ptr<L> = ({ (*h.borrow()).get() });
            'loop_: while !(p).is_null() {
                'for_body: {
                    printf!(b"%d ", p.with(|__s| __s.v));
                }
                p = ({ ((*p.upgrade().deref()).next).get() });
            }
        }
        {
            let __p = field!(({ (*h.borrow()).get() }), next)
                .with_mut(|__v: &mut UniquePtr<L>| __v.release());
            UniquePtr::reset((h.as_pointer()).bind_lvalue(), __p);
        };
        printf!(b"%d", ({ (*h.borrow()).get() }).with(|__s| __s.v));
    }
    printf!(b"\n");
    {
        let a: Value<S> = Rc::new(RefCell::new(S {
            s: SharedPtr::<Vec<i8>>::make((Ptr::<i8>::from_string_literal(b"hi"),)),
            n: 1,
        }));
        let _dtor_a = DestroyGuard::new(&a);
        let b: Value<S> = Rc::new(RefCell::new((*a.borrow()).clone()));
        let _dtor_b = DestroyGuard::new(&b);
        {
            let mut __tmp_6 = { ({ ((*b.borrow()).s).get() }) };
            let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
            __tmp_6.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
        printf!(
            b"%s %ld ",
            (({ ((*a.borrow()).s).get() }).decay()),
            ((*a.borrow()).s).use_count()
        );
        {
            temporary!(__tmp_7: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(S {
                        s: SharedPtr::default(),
                        n: 2,
                    }))
                );
                assign!(b = RvalueRef(__tmp_7))
            })
        };
        printf!(b"%ld", ((*a.borrow()).s).use_count());
    }
    printf!(b"\n");
    {
        let m: Value<Map<Vec<i8>, (Value<Vec<i8>>, Value<SharedPtr<P>>)>> =
            Rc::new(RefCell::new(Map::new()));
        let _dtor_m = DestroyGuard::new(&m);
        {
            temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<SharedPtr<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                match (temporary!(
                    __tmp_10 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                ),)
                {
                    (__tmp_9,) => {
                        ({ (*m.borrow_mut()).subscript_move((__tmp_9), || SharedPtr::default()) })
                    }
                },
                temporary!(
                    __tmp_12 = Rc::new(RefCell::new(SharedPtr::<P>::make((
                        Ptr::<i8>::from_string_literal(b"x"),
                    ))))
                ),
            ) {
                (__tmp_8, __tmp_11) => __tmp_11.with_mut(|__b0| {
                    let __p = std::mem::take(__b0);
                    SharedPtr::assign(((__tmp_8).clone()).bind_lvalue(), __p);
                }),
            }
        };
        {
            temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                P::on_virtual(
                    LvalueRef::bind({
                        (*match (temporary!(
                            __tmp_14 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ),)
                        {
                            (__tmp_13,) => {
                                ({
                                    (*m.borrow_mut())
                                        .subscript_move((__tmp_13), || SharedPtr::default())
                                })
                            }
                        }
                        .upgrade()
                        .deref())
                        .get()
                    }),
                    4,
                )
            })
        };
        {
            temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<SharedPtr<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                match (temporary!(
                    __tmp_17 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                ),)
                {
                    (__tmp_16,) => {
                        ({ (*m.borrow_mut()).subscript_move((__tmp_16), || SharedPtr::default()) })
                    }
                },
                temporary!(__tmp_19 = Rc::new(RefCell::new(SharedPtr::default()))),
            ) {
                (__tmp_15, __tmp_18) => __tmp_18.with_mut(|__b0| {
                    let __p = std::mem::take(__b0);
                    SharedPtr::assign(((__tmp_15).clone()).bind_lvalue(), __p);
                }),
            }
        };
        printf!(b"%zu", (*m.borrow()).len());
    }
    printf!(b"\n");
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>,), OrphanRuleMarker> for T {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            T::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(Ptr<i8>,), OrphanRuleMarker> for P {
    fn construct_from(p: Ptr<Self>, __args: (Ptr<i8>,)) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            {
                temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                P::constructor_1(
                    __p.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_20 = Rc::new(RefCell::new({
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
impl ConstructibleFrom<(), OrphanRuleMarker> for L {
    fn construct_from(p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            L::constructor_1(__p.clone());
            __p
        });
    }
}
impl ConstructibleFrom<(Ptr<i8>,), OrphanRuleMarker> for Vec<i8> {
    fn construct_from(p: Ptr<Vec<i8>>, __args: (Ptr<i8>,)) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
