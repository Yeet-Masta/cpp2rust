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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct V {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<V_VTable>,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<V>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub visit_1: fn(LvalueRef<V>, LvalueRef<Const<A>>),
    pub visit_2: fn(LvalueRef<V>, LvalueRef<Const<B>>),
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
        visit_1: |__this, __a0| pure_virtual_call(),
        visit_2: |__this, __a0| pure_virtual_call(),
    };
    pub fn visit_1_virtual(this: LvalueRef<V>, __a0: LvalueRef<Const<A>>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit_1;
        __f(this, __a0)
    }
    pub fn visit_2_virtual(this: LvalueRef<V>, __a0: LvalueRef<Const<B>>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit_2;
        __f(this, __a0)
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
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<V>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub x: i32,
}
impl A {
    pub fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<V>) {
        let this = this.const_cast();
        let v = v.as_pointer();
        ({
            V::visit_1_virtual(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind((this).clone()),
            )
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        { A { x: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub y: i32,
}
impl B {
    pub fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<V>) {
        let this = this.const_cast();
        let v = v.as_pointer();
        ({
            V::visit_2_virtual(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind((this).clone()),
            )
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for B {
    fn default() -> Self {
        { B { y: 2 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct P {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: V,
    #[offset(8)]
    pub n: i32,
}
impl P {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<P>(offset_of_field!(P, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        visit_1: |__this, __a0| {
            P::visit_1(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<P>(offset_of_field!(P, __base)),
                ),
                __a0,
            )
        },
        visit_2: |__this, __a0| {
            P::visit_2(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<P>(offset_of_field!(P, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn visit_1_virtual(this: LvalueRef<P>, __a0: LvalueRef<Const<A>>) {
        V::visit_1_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_2_virtual(this: LvalueRef<P>, __a0: LvalueRef<Const<B>>) {
        V::visit_2_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<V> for P {
    fn upcast(__p: Ptr<P>) -> Ptr<V> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<P> for V {
    fn downcast(__p: Ptr<V>) -> Ptr<P> {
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
    pub fn visit_1(this: LvalueRef<Self>, a: LvalueRef<Const<A>>) {
        let this = this.as_pointer();
        let a = a.const_cast();
        {
            let __rhs = a.with(|__s| __s.x);
            field!(this, n).with_mut(|__v| *__v = *__v + __rhs)
        };
    }
    pub fn visit_2(this: LvalueRef<Self>, b: LvalueRef<Const<B>>) {
        let this = this.as_pointer();
        let b = b.const_cast();
        {
            let __rhs = (10 * b.with(|__s| __s.y));
            field!(this, n).with_mut(|__v| *__v = *__v + __rhs)
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        V::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, n).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<P>>) {
        let _a0 = _a0.const_cast();
        V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, n).write(_a0.with(|__s| __s.n));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        V::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Q {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: V,
}
impl Q {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<Q>(c"1Q"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Q>(offset_of_field!(Q, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        visit_1: |__this, __a0| {
            Q::visit_3(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Q>(offset_of_field!(Q, __base)),
                ),
                __a0,
            )
        },
        visit_2: |__this, __a0| {
            Q::visit_1(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Q>(offset_of_field!(Q, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn visit_1_virtual(this: LvalueRef<Q>, __a0: LvalueRef<Const<B>>) {
        V::visit_2_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_3_virtual(this: LvalueRef<Q>, __a0: LvalueRef<Const<A>>) {
        V::visit_1_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<V> for Q {
    fn upcast(__p: Ptr<Q>) -> Ptr<V> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Q> for V {
    fn downcast(__p: Ptr<V>) -> Ptr<Q> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Q>(offset_of_field!(Q, __base)))
    }
}
impl Polymorphic for Q {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Q>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Q {
    pub fn visit_1(this: LvalueRef<Self>, b: LvalueRef<Const<B>>) {
        let this = this.as_pointer();
        let b = b.const_cast();
        {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"B")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            {
                let mut __tmp_0 = { b.with(|__s| __s.y) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
            }
        };
    }
    pub fn visit_2(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"int")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
    }
    pub fn visit_3(this: LvalueRef<Self>, a: LvalueRef<Const<A>>) {
        let this = this.as_pointer();
        let a = a.const_cast();
        {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"A")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            {
                let mut __tmp_1 = { a.with(|__s| __s.x) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
            }
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        V::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Q>>) {
        let _a0 = _a0.const_cast();
        V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Q>) {
        let _a0 = _a0.as_pointer();
        V::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, P::constructor_1());
    object!(q, Q::constructor_1());
    let a: Value<A> = Rc::new(RefCell::new(<A>::default()));
    let b: Value<B> = Rc::new(RefCell::new(<B>::default()));
    ({
        A::accept(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
        )
    });
    ({
        B::accept(
            LvalueRef::bind(b.as_pointer()),
            LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
        )
    });
    ({
        A::accept(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(field_ptr!(q.as_pointer(), __base)),
        )
    });
    ({
        B::accept(
            LvalueRef::bind(b.as_pointer()),
            LvalueRef::bind(field_ptr!(q.as_pointer(), __base)),
        )
    });
    ({ Q::visit_2(LvalueRef::bind(q.as_pointer()), 3) });
    {
        {
            let mut __tmp_2 = { { (*p.borrow()).n } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
