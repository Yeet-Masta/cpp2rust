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
    pub __destroy: fn(Ptr<Obs>),
    pub on: fn(LvalueRef<Obs>, i32) -> i32,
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
        __destroy: |_| pure_virtual_call(),
        on: |__this, __a0| pure_virtual_call(),
    };
    pub fn on_virtual(this: LvalueRef<Obs>, __a0: i32) -> i32 {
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
    fn destroy_virtual(this: LvalueRef<Obs>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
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
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Obs,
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
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<P>(offset_of_field!(P, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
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
    pub fn on_virtual(this: LvalueRef<P>, __a0: i32) -> i32 {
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
    fn destroy_virtual(this: LvalueRef<P>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl P {
    pub fn on(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (x + 1);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<P>>) {
        let _a0 = _a0.const_cast();
        Obs::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        Obs::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Obs::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Q_Obs_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Obs>,
    #[offset(8)]
    pub n: i32,
}
impl Q_Obs_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut q: Ptr<Obs>) {
        field!(this, p).write((q).clone());
        field!(this, n).write(2);
    }
    pub fn swap(this: LvalueRef<Self>, o: LvalueRef<Q_Obs_>) {
        let this = this.as_pointer();
        let o = o.as_pointer();
        swap(
            (field_ptr!(this, p)).bind_lvalue(),
            (field_ptr!(o, p)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, n)).bind_lvalue(),
            (field_ptr!(o, n)).bind_lvalue(),
        );
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, p).write(Ptr::<Obs>::null());
    }
}
impl Default for Q_Obs_ {
    fn default() -> Self {
        {
            Q_Obs_ {
                p: Ptr::<Obs>::null(),
                n: 1,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(x, P::constructor_1());
    let a: Value<Q_Obs_> = Rc::new(RefCell::new(<Q_Obs_>::default()));
    object!(
        b,
        Q_Obs_::constructor_2((field_ptr!(x.as_pointer(), __base)))
    );
    ({
        Q_Obs_::swap(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
        )
    });
    printf!(
        b"%d %d\n",
        ({ Obs::on_virtual(LvalueRef::bind({ (*a.borrow()).p.clone() }), 3,) }),
        ((({ (*b.borrow()).p.clone() }).is_null()) as i32)
    );
    ({ Q_Obs_::reset(LvalueRef::bind(a.as_pointer())) });
    printf!(
        b"%d\n",
        (!(!({ (*a.borrow()).p.clone() }).is_null()) as i32)
    );
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
