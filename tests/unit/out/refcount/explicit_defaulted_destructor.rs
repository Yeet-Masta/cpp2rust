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
#[derive(CppRecord)]
#[byte_size(8)]
pub struct N {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl N {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<N>) {
        let o = o.as_pointer();
        field!(this, p).write(field!(o, p).cloned());
        field!(o, p).write(Ptr::<i32>::null());
    }
}
impl Destructible for N {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(field!(this, p).cloned()).is_null() {
            field!(this, p).cloned().with_mut(|__v| __v.postfix_inc());
        }
    }
}
impl Default for N {
    fn default() -> Self {
        {
            N {
                p: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct W {
    #[offset(0)]
    #[byte_size(8)]
    pub a: N,
    #[offset(8)]
    pub x: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub b: N,
}
impl W {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        N::constructor_2(field_ptr!(this, a), RvalueRef::bind(field_ptr!(_a0, a)));
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
        N::constructor_2(field_ptr!(this, b), RvalueRef::bind(field_ptr!(_a0, b)));
    }
}
impl Default for W {
    fn default() -> Self {
        {
            W {
                a: <N>::default(),
                x: 3,
                b: <N>::default(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct P {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<P_VTable>,
    #[offset(8)]
    #[byte_size(8)]
    pub a: N,
}
pub struct P_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<P>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<P>),
    pub __destroy: fn(Ptr<P>),
    pub f: fn(LvalueRef<P>) -> i32,
}
impl P {
    const __VTABLE_0: P_VTable = P_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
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
        f: |__this| P::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<P>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl P {
    fn delete_virtual(__p: Ptr<P>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl P {
    fn destroy_virtual(this: LvalueRef<P>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl P {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, a).write(<N>::default());
    }
}
impl Destructible for P {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&P::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct Q {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: P,
    #[offset(16)]
    #[byte_size(8)]
    pub b: N,
}
impl Q {
    const __VTABLE_0: P_VTable = P_VTable {
        __type: TypeInfo::of::<Q>(c"1Q"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Q>(offset_of_field!(Q, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Q>(offset_of_field!(Q, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Q>(offset_of_field!(Q, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            Q::f(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Q>(offset_of_field!(Q, __base)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<Q>) -> i32 {
        P::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Q {
    fn delete_virtual(__p: Ptr<Q>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Q {
    fn destroy_virtual(this: LvalueRef<Q>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Q {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 2;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        P::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
        field!(this, b).write(<N>::default());
    }
}
impl Destructible for Q {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(32)]
pub struct R {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: Q,
    #[offset(24)]
    #[byte_size(8)]
    pub c: N,
}
impl R {
    const __VTABLE_0: P_VTable = P_VTable {
        __type: TypeInfo::of::<R>(c"1R"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<Q>(offset_of_field!(Q, __base))
                .derived_ptr::<R>(offset_of_field!(R, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<R>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<Q>(offset_of_field!(Q, __base))
                .derived_ptr::<R>(offset_of_field!(R, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<Q>(offset_of_field!(Q, __base))
                .derived_ptr::<R>(offset_of_field!(R, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            Q::f(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Q>(offset_of_field!(Q, __base)),
            ))
        },
    };
}
impl R {
    fn delete_virtual(__p: Ptr<R>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl R {
    fn destroy_virtual(this: LvalueRef<R>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl R {
    pub fn constructor_1(this: Ptr<Self>) {
        Q::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&R::__VTABLE_0));
        field!(this, c).write(<N>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Item_unsigned_int_ {
    #[offset(0)]
    pub value: u32,
}
impl Item_unsigned_int_ {
    pub fn ptr(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field_ptr!(this, value);
    }
    pub fn get(this: LvalueRef<Self>, mut out: Ptr<Ptr<u32>>) -> bool {
        let this = this.as_pointer();
        out.write(field_ptr!(this, value));
        return true;
    }
    pub fn get2(this: LvalueRef<Self>, mut out: Ptr<Ptr<u32>>) -> bool {
        let this = this.as_pointer();
        out.write(field_ptr!(this, value));
        return true;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct Item_W_ {
    #[offset(0)]
    #[byte_size(24)]
    pub value: W,
}
impl Item_W_ {
    pub fn get(this: LvalueRef<Self>, mut out: Ptr<Ptr<W>>) -> bool {
        let this = this.as_pointer();
        out.write(field_ptr!(this, value));
        return true;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Item_W_>) {
        let _a0 = _a0.as_pointer();
        W::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Item_W_ {
    fn default() -> Self {
        {
            Item_W_ {
                value: <W>::default(),
            }
        }
    }
}
pub fn end_0(mut p: Ptr<W>) {
    Destructible::destroy(ReferenceBinding::bind_lvalue(p.postfix_dec()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<i32> = Rc::new(RefCell::new(0));
    let mut w: Ptr<W> =
        libcc2rs::c_malloc((2_usize).wrapping_mul(24usize as usize)).reinterpret_cast::<W>();
    {
        let __p = ((w).to_any()).reinterpret_cast::<W>();
        (__p.clone()).write(<W>::default());
        __p
    };
    {
        let __p = ((w.offset((1) as isize)).to_any()).reinterpret_cast::<W>();
        (__p.clone()).write(<W>::default());
        __p
    };
    let __rhs = {
        let __rhs = {
            field!(field!(elem!(w, 1), a), p).write(c.as_pointer());
            field!(field!(elem!(w, 1), a), p).cloned()
        };
        field!(field!(elem!(w, 1), b), p).write(__rhs);
        field!(field!(elem!(w, 1), b), p).cloned()
    };
    field!(field!(w, a), p).write(__rhs);
    {
        end_0(w.offset((1) as isize))
    };
    printf!(b"%d\n", *c.borrow());
    Destructible::destroy(ReferenceBinding::bind_lvalue((w).clone()));
    printf!(b"%d\n", *c.borrow());
    libcc2rs::c_free((w).to_any());
    let mut m: AnyPtr = libcc2rs::c_malloc(32usize);
    let mut p: Ptr<P> = ({
        let __p = (m).reinterpret_cast::<R>();
        R::constructor_1(__p.clone());
        __p
    })
    .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
    let mut r: Ptr<R> = (p).map_non_null(|__p| {
        __p.derived_ptr::<Q>(offset_of_field!(Q, __base))
            .derived_ptr::<R>(offset_of_field!(R, __base))
    });
    let __rhs = {
        let __rhs = {
            field!(field!(r, c), p).write(c.as_pointer());
            field!(field!(r, c), p).cloned()
        };
        field!(field!(field!(r, __base), b), p).write(__rhs);
        field!(field!(field!(r, __base), b), p).cloned()
    };
    field!(field!(field!(field!(r, __base), __base), a), p).write(__rhs);
    printf!(b"%d\n", { P::f_virtual(LvalueRef::bind((p).clone()),) });
    {
        P::destroy_virtual(LvalueRef::bind((p).clone()))
    };
    printf!(b"%d\n", *c.borrow());
    libcc2rs::c_free((m).clone());
    object!(q, Q::constructor_1());
    (*q.borrow_mut()).__base.a.p = c.as_pointer();
    (*q.borrow_mut()).b.p = c.as_pointer();
    let i: Value<Item_unsigned_int_> = Rc::new(RefCell::new(Item_unsigned_int_ { value: 5_u32 }));
    let u: Value<Ptr<u32>> = Rc::new(RefCell::new(Ptr::<u32>::null()));
    let v: Value<Ptr<u32>> = Rc::new(RefCell::new(Ptr::<u32>::null()));
    {
        Item_unsigned_int_::get(LvalueRef::bind(i.as_pointer()), u.as_pointer())
    };
    {
        Item_unsigned_int_::get2(LvalueRef::bind(i.as_pointer()), v.as_pointer())
    };
    printf!(
        b"%u %u %u\n",
        { (*u.borrow()).read() },
        { (*v.borrow()).read() },
        ({ Item_unsigned_int_::ptr(LvalueRef::bind(i.as_pointer()),) }).read()
    );
    let j: Value<Item_W_> = Rc::new(RefCell::new(<Item_W_>::default()));
    let _dtor_j = DestroyGuard::new(&j);
    let k: Value<Ptr<W>> = Rc::new(RefCell::new(Ptr::<W>::null()));
    {
        Item_W_::get(LvalueRef::bind(j.as_pointer()), k.as_pointer())
    };
    printf!(b"%d\n", field!(*k.borrow(), x).read());
    0
}
pub fn __cpp2rust_init_globals() {}
