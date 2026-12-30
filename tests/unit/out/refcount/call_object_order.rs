extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct I {
    #[offset(0)]
    pub v: i32,
}
impl I {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<I>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct C {
    #[offset(0)]
    pub v: i32,
}
impl C {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<C>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
impl Destructible for C {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub base: i32,
}
impl B {
    pub fn f(this: LvalueRef<Self>, i: ParameterObject<I>, mut k: i32) -> i32 {
        let i = i.as_pointer();
        let this = this.as_pointer();
        return ((this.with(|__s| __s.base) + i.with(|__s| __s.v)) + k);
    }
    pub fn g(this: LvalueRef<Self>, i: ParameterObject<C>, k: LvalueRef<Const<i32>>) -> i32 {
        let i = i.as_pointer();
        let this = this.as_pointer();
        let k = k.const_cast();
        return ({ (this.with(|__s| __s.base) + i.with(|__s| __s.v)) } + { (k.read()) });
    }
    pub fn h(this: LvalueRef<Self>, i: LvalueRef<Const<I>>) -> i32 {
        let this = this.as_pointer();
        let i = i.const_cast();
        return ({ this.with(|__s| __s.base) } + { i.with(|__s| __s.v) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: B,
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
pub fn rb_0(mut b: Ptr<B>) -> Ptr<B> {
    printf!(b"r ");
    return b;
}
pub fn rd_1(mut b: Ptr<D>) -> Ptr<D> {
    printf!(b"r ");
    return b;
}
pub fn rr_2(b: LvalueRef<B>) -> LvalueRef<B> {
    let b = b.as_pointer();
    printf!(b"r ");
    return LvalueRef::bind((b).clone());
}
pub fn a_3(mut x: i32) -> i32 {
    printf!(b"a%d ", x);
    return x;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let b: Value<B> = Rc::new(RefCell::new(B { base: 1 }));
    let d: Value<D> = Rc::new(RefCell::new(<D>::default()));
    (*d.borrow_mut()).__base.base = 2;
    {
        temporary!(__tmp_0: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = ({ rb_0((b.as_pointer())) });
                temporary!(
                    __tmp_0,
                    I::constructor_1(__tmp_0.as_pointer(), ({ a_3(3,) }))
                );
                B::f(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(__tmp_0.as_pointer()),
                    ({ a_3(4) }),
                )
            })
        )
    };
    {
        temporary!(__tmp_1: Value<C > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = ({ rb_0((b.as_pointer())) });
                temporary!(
                    __tmp_1,
                    C::constructor_1(__tmp_1.as_pointer(), ({ a_3(3,) }))
                );
                temporary!(__tmp_2 = Rc::new(RefCell::new(({ a_3(4,) }))));
                B::g(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(__tmp_1.as_pointer()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_3: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = ({ rb_0((b.as_pointer())) });
                temporary!(
                    __tmp_3,
                    I::constructor_1(__tmp_3.as_pointer(), ({ a_3(3,) }))
                );
                B::h(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_4: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = field_ptr!(({ rd_1((d.as_pointer()),) }), __base);
                temporary!(
                    __tmp_4,
                    I::constructor_1(__tmp_4.as_pointer(), ({ a_3(3,) }))
                );
                B::f(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(__tmp_4.as_pointer()),
                    ({ a_3(4) }),
                )
            })
        )
    };
    {
        temporary!(__tmp_5: Value<C > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = field_ptr!(({ rd_1((d.as_pointer()),) }), __base);
                temporary!(
                    __tmp_5,
                    C::constructor_1(__tmp_5.as_pointer(), ({ a_3(3,) }))
                );
                temporary!(__tmp_6 = Rc::new(RefCell::new(({ a_3(4,) }))));
                B::g(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(__tmp_5.as_pointer()),
                    LvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_7: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = field_ptr!(({ rd_1((d.as_pointer()),) }), __base);
                temporary!(
                    __tmp_7,
                    I::constructor_1(__tmp_7.as_pointer(), ({ a_3(3,) }))
                );
                B::h(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_8: Value<C > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = ({ rr_2(LvalueRef::bind(b.as_pointer())) }).as_pointer();
                temporary!(
                    __tmp_8,
                    C::constructor_1(__tmp_8.as_pointer(), ({ a_3(3,) }))
                );
                temporary!(__tmp_9 = Rc::new(RefCell::new(({ a_3(4,) }))));
                B::g(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(__tmp_8.as_pointer()),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            })
        )
    };
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct V {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<V_VTable>,
    #[offset(8)]
    pub b: i32,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<V>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<V>, ParameterObject<I>, LvalueRef<Const<i32>>) -> i32,
}
impl V {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<V>(c"1V"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        f: |__this, __a0, __a1| V::f(LvalueRef::bind(__this.as_pointer()), __a0, __a1),
    };
    pub fn f_virtual(
        this: LvalueRef<V>,
        __a0: ParameterObject<I>,
        __a1: LvalueRef<Const<i32>>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for V {
    fn dynamic_cast<__D: 'static>(__p: Ptr<V>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl V {
    pub fn f(this: LvalueRef<Self>, i: ParameterObject<I>, k: LvalueRef<Const<i32>>) -> i32 {
        let i = i.as_pointer();
        let this = this.as_pointer();
        let k = k.const_cast();
        return ({ (this.with(|__s| __s.b) + i.with(|__s| __s.v)) } + { (k.read()) });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        field!(this, b).write(0_i32);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<V>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        field!(this, b).write(_a0.with(|__s| __s.b));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct W {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: V,
}
impl W {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<W>(offset_of_field!(W, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        f: |__this, __a0, __a1| {
            W::f(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<W>(offset_of_field!(W, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn f_virtual(
        this: LvalueRef<W>,
        __a0: ParameterObject<I>,
        __a1: LvalueRef<Const<i32>>,
    ) -> i32 {
        V::f_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<V> for W {
    fn upcast(__p: Ptr<W>) -> Ptr<V> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<W> for V {
    fn downcast(__p: Ptr<V>) -> Ptr<W> {
        (__p).map_non_null(|__p| __p.derived_ptr::<W>(offset_of_field!(W, __base)))
    }
}
impl Polymorphic for W {
    fn dynamic_cast<__D: 'static>(__p: Ptr<W>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl W {
    pub fn f(this: LvalueRef<Self>, i: ParameterObject<I>, k: LvalueRef<Const<i32>>) -> i32 {
        let i = i.as_pointer();
        let this = this.as_pointer();
        let k = k.const_cast();
        return ({ i.with(|__s| __s.v) } * { (k.read()) });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        V::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.const_cast();
        V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        V::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
    }
}
pub fn rv_4(mut v: Ptr<V>) -> Ptr<V> {
    printf!(b"r ");
    return v;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct O {
    #[offset(0)]
    pub n: i32,
}
impl O {
    pub fn operator_shl(this: LvalueRef<Self>, i: ParameterObject<I>) -> LvalueRef<O> {
        let i = i.as_pointer();
        let this = this.as_pointer();
        {
            let __rhs = i.with(|__s| __s.v);
            field!(this, n).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_index(this: LvalueRef<Self>, i: ParameterObject<I>) -> i32 {
        let i = i.as_pointer();
        let this = this.as_pointer();
        return (this.with(|__s| __s.n) + i.with(|__s| __s.v));
    }
    pub fn operator_call(
        this: LvalueRef<Self>,
        i: ParameterObject<I>,
        j: LvalueRef<Const<i32>>,
    ) -> i32 {
        let i = i.as_pointer();
        let this = this.as_pointer();
        let j = j.const_cast();
        return ({ (this.with(|__s| __s.n) + i.with(|__s| __s.v)) } + { (j.read()) });
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, i: ParameterObject<I>) -> LvalueRef<O> {
        let i = i.as_pointer();
        let this = this.as_pointer();
        {
            let __rhs = i.with(|__s| __s.v);
            field!(this, n).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for O {
    fn default() -> Self {
        { O { n: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct F {
    #[offset(0)]
    pub n: i32,
}
impl F {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for F {
    fn default() -> Self {
        { F { n: 0 } }
    }
}
pub fn operator_shl_5(f: LvalueRef<F>, x: LvalueRef<Const<i32>>) -> LvalueRef<F> {
    let f = f.as_pointer();
    let x = x.const_cast();
    {
        let __rhs = (x.read());
        field!(f, n).with_mut(|__v| *__v = *__v + __rhs)
    };
    return LvalueRef::bind((f).clone());
}
pub fn operator_shr_6(f: LvalueRef<F>, x: ParameterObject<I>) -> LvalueRef<F> {
    let x = x.as_pointer();
    let f = f.as_pointer();
    {
        let __rhs = x.with(|__s| __s.v);
        field!(f, n).with_mut(|__v| *__v = *__v + __rhs)
    };
    return LvalueRef::bind((f).clone());
}
pub fn ro_7(o: LvalueRef<O>) -> LvalueRef<O> {
    let o = o.as_pointer();
    printf!(b"r ");
    return LvalueRef::bind((o).clone());
}
pub fn rf_8(o: LvalueRef<F>) -> LvalueRef<F> {
    let o = o.as_pointer();
    printf!(b"r ");
    return LvalueRef::bind((o).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Run {}
impl Run {
    pub fn constructor_1(this: Ptr<Self>) {
        object!(w, W::constructor_1());
        (*w.borrow_mut()).__base.b = 5;
        {
            temporary!(__tmp_10: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            printf!(
                b"%d\n",
                ({
                    let __object = ({ rv_4((field_ptr!(w.as_pointer(), __base))) });
                    temporary!(
                        __tmp_10,
                        I::constructor_1(__tmp_10.as_pointer(), ({ a_3(3,) }))
                    );
                    temporary!(__tmp_11 = Rc::new(RefCell::new(({ a_3(4,) }))));
                    V::f_virtual(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(__tmp_10.as_pointer()),
                        LvalueRef::bind(__tmp_11.as_pointer()),
                    )
                })
            )
        };
        let o: Value<O> = Rc::new(RefCell::new(<O>::default()));
        {
            temporary!(__tmp_12: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = ({
                    let __object = ({ ro_7(LvalueRef::bind(o.as_pointer())) }).as_pointer();
                    temporary!(
                        __tmp_12,
                        I::constructor_1(__tmp_12.as_pointer(), ({ a_3(1,) }))
                    );
                    O::operator_shl(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(__tmp_12.as_pointer()),
                    )
                })
                .as_pointer();
                temporary!(
                    __tmp_13,
                    I::constructor_1(__tmp_13.as_pointer(), ({ a_3(2,) }))
                );
                O::operator_shl(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(__tmp_13.as_pointer()),
                )
            })
        };
        {
            temporary!(__tmp_14: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            printf!(
                b"%d\n",
                ({
                    let __object = ({ ro_7(LvalueRef::bind(o.as_pointer())) }).as_pointer();
                    temporary!(
                        __tmp_14,
                        I::constructor_1(__tmp_14.as_pointer(), ({ a_3(3,) }))
                    );
                    O::operator_index(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(__tmp_14.as_pointer()),
                    )
                })
            )
        };
        {
            temporary!(__tmp_15: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            printf!(
                b"%d\n",
                ({
                    let __object = ({ ro_7(LvalueRef::bind(o.as_pointer())) }).as_pointer();
                    temporary!(
                        __tmp_15,
                        I::constructor_1(__tmp_15.as_pointer(), ({ a_3(4,) }))
                    );
                    temporary!(__tmp_16 = Rc::new(RefCell::new(({ a_3(5,) }))));
                    O::operator_call(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(__tmp_15.as_pointer()),
                        LvalueRef::bind(__tmp_16.as_pointer()),
                    )
                })
            )
        };
        {
            temporary!(__tmp_17: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_17,
                    I::constructor_1(__tmp_17.as_pointer(), ({ a_3(6,) }))
                );
                O::operator_add_assign(
                    LvalueRef::bind(({ ro_7(LvalueRef::bind(o.as_pointer())) }).as_pointer()),
                    ParameterObject::bind(__tmp_17.as_pointer()),
                )
            })
        };
        printf!(b"%d\n", { (*o.borrow()).n });
        let f: Value<F> = Rc::new(RefCell::new(<F>::default()));
        {
            temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let _f: Ptr<F> = ({
                    let _f: Ptr<F> = ({ rf_8(LvalueRef::bind(f.as_pointer())) }).as_pointer();
                    temporary!(__tmp_18 = Rc::new(RefCell::new(({ a_3(1,) }))));
                    operator_shl_5(LvalueRef::bind(_f), LvalueRef::bind(__tmp_18.as_pointer()))
                })
                .as_pointer();
                temporary!(__tmp_19 = Rc::new(RefCell::new(({ a_3(2,) }))));
                operator_shl_5(LvalueRef::bind(_f), LvalueRef::bind(__tmp_19.as_pointer()))
            })
        };
        {
            temporary!(__tmp_20: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<I > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let _f: Ptr<F> = ({
                    let _f: Ptr<F> = ({ rf_8(LvalueRef::bind(f.as_pointer())) }).as_pointer();
                    temporary!(
                        __tmp_20,
                        I::constructor_1(__tmp_20.as_pointer(), ({ a_3(3,) }))
                    );
                    operator_shr_6(
                        LvalueRef::bind(_f),
                        ParameterObject::bind(__tmp_20.as_pointer()),
                    )
                })
                .as_pointer();
                temporary!(
                    __tmp_21,
                    I::constructor_1(__tmp_21.as_pointer(), ({ a_3(4,) }))
                );
                operator_shr_6(
                    LvalueRef::bind(_f),
                    ParameterObject::bind(__tmp_21.as_pointer()),
                )
            })
        };
        printf!(b"%d\n", { (*f.borrow()).n });
    }
}
thread_local!(
    pub static run_9: Value<Run> = Rc::new(RefCell::new({
        let __v: Value<Run> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Run::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn __cpp2rust_init_globals() {
    let _ = run_9.with(|_| ());
}
