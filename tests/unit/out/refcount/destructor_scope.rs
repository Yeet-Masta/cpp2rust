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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub id: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    let mut __tmp_0 = { this.with(|__s| __s.id) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    let mut __tmp_1 = { this.with(|__s| __s.id) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
        field!(this, id).write(-1_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    #[byte_size(4)]
    pub b: T,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>) {
        T::constructor_1(field_ptr!(this, b), 1);
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"B ")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(12)]
pub struct M {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: B,
    #[offset(4)]
    #[byte_size(4)]
    pub t: T,
    #[offset(8)]
    pub n: i32,
}
impl Upcast<B> for M {
    fn upcast(__p: Ptr<M>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<M> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<M> {
        (__p).map_non_null(|__p| __p.derived_ptr::<M>(offset_of_field!(M, __base)))
    }
}
impl M {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        B::constructor_1(field_ptr!(this, __base));
        T::constructor_1(field_ptr!(this, t), 9);
        field!(this, n).write(n);
    }
}
impl Destructible for M {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        '__body: {
            object!(l, T::constructor_1(8));
            if (this.with(|__s| __s.n) == 1) {
                break '__body;
            }
            if (this.with(|__s| __s.n) == 2) {
                object!(k, T::constructor_1(7));
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"x ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                break '__body;
            }
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"m ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, t)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct V {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<V_VTable>,
    #[offset(8)]
    #[byte_size(4)]
    pub t: T,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<V>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<V>),
    pub __destroy: fn(Ptr<V>),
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
    fn delete_virtual(__p: Ptr<V>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl V {
    fn destroy_virtual(this: LvalueRef<V>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl V {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<V>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        field!(this, t).write(_a0.with(|__s| __s.t.clone()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        T::constructor_1(field_ptr!(this, t), 3);
    }
}
impl Destructible for V {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        '__body: {
            object!(l, T::constructor_1(2));
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"V ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, t)));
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
pub struct W {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: V,
    #[offset(12)]
    #[byte_size(4)]
    pub w: T,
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
        __delete: |__this| {
            let __p = (__this).derived_ptr::<W>(offset_of_field!(W, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<W>(offset_of_field!(W, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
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
    fn delete_virtual(__p: Ptr<W>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl W {
    fn destroy_virtual(this: LvalueRef<W>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl W {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.const_cast();
        V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
        field!(this, w).write(_a0.with(|__s| __s.w.clone()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        V::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
        T::constructor_1(field_ptr!(this, w), 4);
    }
}
impl Destructible for W {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
        '__body: {
            object!(l, T::constructor_1(5));
            if (this.with(|__s| __s.__base.t.id) != 0) {
                break '__body;
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, w)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    object!(m, M::constructor_1(i));
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                };
            }
            i.postfix_inc();
        }
    }
    {
        object!(w, W::constructor_1());
    }
    let mut v: Ptr<V> = ({
        let __p = Ptr::alloc(<W as ZeroInitialization>::zero_init());
        W::constructor_1(__p.clone());
        __p
    })
    .map_non_null(|__p| field_ptr!(__p, __base));
    {
        let __p = (v).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
