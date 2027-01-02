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
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"+")))
                    });
                };
                {
                    let mut __tmp_0 = { field!(this, id).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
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
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"-")))
                    });
                };
                {
                    let mut __tmp_1 = { field!(this, id).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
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
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"B ")))
            });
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
            if field!(this, n).read() == 1 {
                break '__body;
            }
            if field!(this, n).read() == 2 {
                object!(k, T::constructor_1(7));
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"x ")))
                    });
                };
                break '__body;
            }
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"m ")))
                });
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
        field!(this, t).write(field!(_a0, t).cloned());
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
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"V ")))
                });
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
        field!(this, w).write(field!(_a0, w).cloned());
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
            if field!(field!(field!(this, __base), t), id).read() != 0 {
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
        'loop_: while i < 4 {
            'for_body: {
                {
                    object!(m, M::constructor_1(i));
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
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
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    0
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
