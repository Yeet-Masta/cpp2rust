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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<A_VTable>,
    #[offset(8)]
    pub x: i32,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<A>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<A>),
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        f: |__this| A::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<A>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl A {
    pub fn f(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, x).write(n);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, x).write(field!(_a0, x).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct B {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: A,
    #[offset(12)]
    pub y: i32,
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
            None
        },
        f: |__this| A::f(LvalueRef::bind(__this.as_pointer())),
    };
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        A::constructor_1(field_ptr!(this, __base), n - 1);
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, y).write(n);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        A::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, y).write(field!(_a0, y).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        A::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, y).write({ (*_a0.upgrade().deref()).y });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Z {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Z_VTable>,
    #[offset(8)]
    pub z: i32,
}
pub struct Z_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Z>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Z>),
    pub __destroy: fn(Ptr<Z>),
}
impl Z {
    const __VTABLE_0: Z_VTable = Z_VTable {
        __type: TypeInfo::of::<Z>(c"1Z"),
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
impl Z {
    fn delete_virtual(__p: Ptr<Z>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Z {
    fn destroy_virtual(this: LvalueRef<Z>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Z {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Z>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Z::__VTABLE_0));
        field!(this, z).write(field!(_a0, z).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Z::__VTABLE_0));
        field!(this, z).write(9);
    }
}
impl Destructible for Z {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Z::__VTABLE_0));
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
pub struct C {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: B,
    #[offset(16)]
    #[byte_size(16)]
    pub __base_1: Z,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<B>(offset_of_field!(B, __base))
                .derived_ptr::<C>(offset_of_field!(C, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        f: |__this| A::f(LvalueRef::bind(__this.as_pointer())),
    };
    const __VTABLE_1: Z_VTable = Z_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl C {
    fn delete_virtual(__p: Ptr<C>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl C {
    fn destroy_virtual(this: LvalueRef<C>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base), 7);
        Z::constructor_1(field_ptr!(this, __base_1));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&C::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        B::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Z::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&C::__VTABLE_1));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        B::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Z::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&C::__VTABLE_1));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(b, B::constructor_1(2));
    let mut bp: Ptr<A> = field_ptr!(b.as_pointer(), __base);
    let mut vp: AnyPtr = {
        let __p = (bp).clone();
        if __p.is_null() {
            AnyPtr::default()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<()>())
                .map_or(AnyPtr::default(), |__r| *__r.downcast().unwrap())
        }
    };
    printf!(
        b"%d %d\n",
        field!(vp.reinterpret_cast::<A>(), x).read(),
        field!(vp.reinterpret_cast::<B>(), y).read()
    );
    object!(c, C::constructor_1());
    let mut z: Ptr<Z> = field_ptr!(c.as_pointer(), __base_1);
    let mut most: AnyPtr = {
        let __p = (z).clone();
        if __p.is_null() {
            AnyPtr::default()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<()>())
                .map_or(AnyPtr::default(), |__r| *__r.downcast().unwrap())
        }
    };
    printf!(
        b"%d %d %d\n",
        ({ (most).clone() } == { (c.as_pointer()).to_any() }) as i32,
        field!(most.reinterpret_cast::<A>(), x).read(),
        field!(field!(most.reinterpret_cast::<C>(), __base_1), z).read()
    );
    let mut v: AnyPtr = (c.as_pointer()).to_any();
    let mut a: Ptr<A> = v.reinterpret_cast::<A>();
    printf!(
        b"%d %d\n",
        field!(a, x).read(),
        ({
            std_type_info::operator_eq(
                LvalueRef::bind(
                    ({
                        type_info_of_0({
                            let __p: Ptr<A> = (a).clone();
                            if __p.is_null() {
                                Ptr::<i8>::null()
                            } else {
                                let __p = __p.clone();
                                __p.with(|__s| __s.__vptr).get().__type.name()
                            }
                        })
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"1C")) }).const_cast(),
                ),
            )
        }) as i32
    );
    0
}
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_2> = (*first_3.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_2 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_3.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_3.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_3.with(Value::clone).borrow(), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_2 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_2>,
}
thread_local!(
    static first_3: Value<Ptr<Node_2>> = Rc::new(RefCell::new(Ptr::<Node_2>::null()));
);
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
    let _ = in_place_index_1.with(|_| ());
}
