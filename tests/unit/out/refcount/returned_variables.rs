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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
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
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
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
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_array_new_length {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_array_new_length::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                    .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                        std_bad_array_new_length,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_array_new_length>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_bad_array_new_length {
    fn delete_virtual(__p: Ptr<std_bad_array_new_length>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_array_new_length");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_alloc::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub i: i32,
}
impl X {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<X>>) {
        let o = o.const_cast();
        field!(this, i).write(field!(o, i).read());
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, mut n: i32) {
        field!(this, i).write(n);
    }
}
impl Destructible for X {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl Default for X {
    fn default() -> Self {
        { X { i: 0 } }
    }
}
pub fn one_1(__return: Ptr<X>) {
    let x: Ptr<X> = __return.clone();
    X::constructor_3(__return.clone(), 1);
    let _returned_x = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    _returned_x.release();
    return;
}
pub fn two_2(__return: Ptr<X>, mut b: bool) {
    let x: Ptr<X> = __return.clone();
    X::constructor_3(__return.clone(), 2);
    let _returned_x = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    if b {
        _returned_x.release();
        return;
    }
    field!(x, i).write(3);
    _returned_x.release();
    return;
}
pub fn three_3(__return: Ptr<X>) {
    let t: Ptr<X> = __return.clone();
    X::constructor_3(__return.clone(), 4);
    let _returned_t = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    field!(t, i).with_mut(|__v| __v.postfix_inc());
    _returned_t.release();
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Agg {
    #[offset(0)]
    #[byte_size(4)]
    pub a: X,
    #[offset(4)]
    #[byte_size(4)]
    pub b: X,
}
impl Agg {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Agg>>) {
        let _a0 = _a0.const_cast();
        X::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        X::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Agg>) {
        let _a0 = _a0.as_pointer();
        X::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        X::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Agg {
    fn default() -> Self {
        {
            Agg {
                a: <X>::default(),
                b: <X>::default(),
            }
        }
    }
}
pub fn agg_4(__return: Ptr<Agg>) {
    let r: Ptr<Agg> = __return.clone();
    {
        X::constructor_3(field_ptr!(__return.clone(), a), 1);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = field_ptr!(__return.clone(), a);
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
            }
        });
        X::constructor_3(field_ptr!(__return.clone(), b), 2);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = field_ptr!(__return.clone(), b);
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
            }
        });
    };
    let _returned_r = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    _returned_r.release();
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Self_ {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<Self_>,
}
impl Self_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, self_).write((this).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Self_>>) {
        let _a0 = _a0.const_cast();
        field!(this, self_).write((this).clone());
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, self_).cloned() == this;
    }
}
pub fn make_5(__return: Ptr<Self_>) {
    let s: Ptr<Self_> = __return.clone();
    Self_::constructor_1(__return.clone());
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(16)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub s: Self_,
    #[offset(8)]
    pub n: i32,
}
impl Holder {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = _a0.const_cast();
        Self_::constructor_2(field_ptr!(this, s), LvalueRef::bind(field_ptr!(_a0, s)));
        field!(this, n).write(field!(_a0, n).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        Self_::constructor_2(field_ptr!(this, s), LvalueRef::bind(field_ptr!(_a0, s)));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self_::constructor_1(field_ptr!(this, s));
        field!(this, n).write(0_i32);
    }
}
pub fn hold_6(__return: Ptr<Holder>) {
    {
        Self_::constructor_1(field_ptr!(__return.clone(), s));
        (field_ptr!(__return.clone(), n)).write(1);
    };
    return;
}
pub fn ok_7(h: LvalueRef<Const<Holder>>) -> bool {
    let h = h.const_cast();
    return { Self_::ok(LvalueRef::bind(field_ptr!(h, s))) };
}
pub fn take_8(h: ParameterObject<Holder>) -> bool {
    let h = h.as_pointer();
    return { Self_::ok(LvalueRef::bind(field_ptr!(h, s))) };
}
pub fn which_9(mut n: i32) -> i32 {
    return if false { n } else { -n };
}
thread_local!(
    pub static g1_10: Value<i32> = Rc::new(RefCell::new(1 as i32));
);
thread_local!(
    pub static g2_11: Value<i32> = Rc::new(RefCell::new(2 as i32));
);
thread_local!(
    pub static g3_12: Value<i32> = Rc::new(RefCell::new(3 as i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Cov {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Cov_VTable>,
}
pub struct Cov_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Cov>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Cov>),
    pub __destroy: fn(Ptr<Cov>),
    pub clone: fn(LvalueRef<Const<Cov>>) -> Ptr<Cov>,
    pub id: fn(LvalueRef<Const<Cov>>) -> i32,
}
impl Cov {
    const __VTABLE_0: Cov_VTable = Cov_VTable {
        __type: TypeInfo::of::<Cov>(c"3Cov"),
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
        clone: |__this| Cov::clone(LvalueRef::bind(__this.const_cast())),
        id: |__this| Cov::id(LvalueRef::bind(__this.const_cast())),
    };
    pub fn clone_virtual(this: LvalueRef<Const<Cov>>) -> Ptr<Cov> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn id_virtual(this: LvalueRef<Const<Cov>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().id;
        __f(this)
    }
}
impl Cov {
    fn delete_virtual(__p: Ptr<Cov>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Cov {
    fn destroy_virtual(this: LvalueRef<Cov>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Cov {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<Cov> {
        let this = this.const_cast();
        return {
            let __p = Ptr::alloc(<Cov as ZeroInitialization>::zero_init());
            Cov::constructor_2(__p.clone(), LvalueRef::bind((this).clone()));
            __p
        };
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Cov::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Cov>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Cov::__VTABLE_0));
    }
}
impl Destructible for Cov {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Cov::__VTABLE_0));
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
#[byte_size(8)]
pub struct Other {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Other_VTable>,
}
pub struct Other_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Other>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Other>),
    pub __destroy: fn(Ptr<Other>),
    pub o: fn(LvalueRef<Const<Other>>) -> i32,
}
impl Other {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Other>(c"5Other"),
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
        o: |__this| Other::o(LvalueRef::bind(__this.const_cast())),
    };
    pub fn o_virtual(this: LvalueRef<Const<Other>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().o;
        __f(this)
    }
}
impl Other {
    fn delete_virtual(__p: Ptr<Other>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Other {
    fn destroy_virtual(this: LvalueRef<Other>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Other {
    pub fn o(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 9;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Other>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
    }
}
impl Destructible for Other {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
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
pub struct Der {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Other,
    #[offset(8)]
    #[byte_size(8)]
    pub __base_1: Cov,
}
impl Der {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Cov>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        o: |__this| Other::o(LvalueRef::bind(__this.const_cast())),
    };
    const __VTABLE_1: Cov_VTable = Cov_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            let __r = Der::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Der>(offset_of_field!(Der, __base_1)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base_1))
        },
        id: |__this| {
            Der::id(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Der>(offset_of_field!(Der, __base_1)),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<Der>>) -> Ptr<Der> {
        let __r = Cov::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base_1)),
        ));
        (__r).map_non_null(|__p| __p.derived_ptr::<Der>(offset_of_field!(Der, __base_1)))
    }
    pub fn id_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Cov::id_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base_1)),
        ))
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
    fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<Der> {
        let this = this.const_cast();
        return {
            let __p = Ptr::alloc(<Der as ZeroInitialization>::zero_init());
            Der::constructor_2(__p.clone(), LvalueRef::bind((this).clone()));
            __p
        };
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 2;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Der>>) {
        let _a0 = _a0.const_cast();
        Other::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        Cov::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Der::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Der>) {
        let _a0 = _a0.as_pointer();
        Other::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        Cov::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Der::__VTABLE_1));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Other::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        Cov::constructor_1(field_ptr!(this, __base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Der::__VTABLE_1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct VB {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<VB_VTable>,
    #[offset(8)]
    pub v: i32,
}
pub struct VB_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<VB>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<VB>),
    pub __destroy: fn(Ptr<VB>),
    pub me: fn(LvalueRef<VB>) -> Ptr<VB>,
}
impl VB {
    const __VTABLE_0: VB_VTable = VB_VTable {
        __type: TypeInfo::of::<VB>(c"2VB"),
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
        me: |__this| VB::me(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn me_virtual(this: LvalueRef<VB>) -> Ptr<VB> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().me;
        __f(this)
    }
}
impl VB {
    fn delete_virtual(__p: Ptr<VB>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl VB {
    fn destroy_virtual(this: LvalueRef<VB>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl VB {
    pub fn me(this: LvalueRef<Self>) -> Ptr<VB> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<VB>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&VB::__VTABLE_0));
        field!(this, v).write(field!(_a0, v).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&VB::__VTABLE_0));
        field!(this, v).write(5);
    }
}
impl Destructible for VB {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&VB::__VTABLE_0));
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
#[byte_size(64)]
pub struct VD {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<VB>,
    #[offset(16)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<VB>,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<VD_VTable>,
    #[offset(32)]
    pub d: i32,
}
pub struct VD_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<VD>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub me: fn(LvalueRef<VD>) -> Ptr<VD>,
}
impl VD {
    const __VTABLE_0: VB_VTable = VB_VTable {
        __type: TypeInfo::of::<VD>(c"2VD"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<VB>::owner::<VD>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<VD>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<VB>::owner::<VD>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<VB>::owner::<VD>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        me: |__this| {
            let __r = VD::me(LvalueRef::bind(VirtualBase::<VB>::owner::<VD>(
                &(__this.as_pointer()),
            )));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
        },
    };
    const __VTABLE_1: VD_VTable = VD_VTable {
        __type: TypeInfo::of::<VD>(c"2VD"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        me: |__this| VD::me(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn me_virtual(this: LvalueRef<VD>) -> Ptr<VD> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().me;
        __f(this)
    }
}
impl VD {
    fn delete_virtual(__p: Ptr<VD>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl VD {
    fn destroy_virtual(this: LvalueRef<VD>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl VD {
    pub fn me(this: LvalueRef<Self>) -> Ptr<VD> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<VD>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<VD>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            VB::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&VD::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&VD::__VTABLE_1));
        field!(this, d).write(field!(_a0, d).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<VD>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<VD>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            VB::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&VD::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&VD::__VTABLE_1));
        field!(this, d).write({ (*_a0.upgrade().deref()).d });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            VB::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&VD::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&VD::__VTABLE_1));
        field!(this, d).write(6);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(136)]
pub struct VE {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<VB>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<VB>,
    #[offset(24)]
    #[byte_size(8)]
    pub __base: Other,
    #[offset(32)]
    #[byte_size(64)]
    pub __base_1: VD,
    #[offset(96)]
    pub e: i32,
}
impl VE {
    const __VTABLE_0: VB_VTable = VB_VTable {
        __type: TypeInfo::of::<VE>(c"2VE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<VB>::owner::<VE>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<VE>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<VD>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(VD, VE)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(VD, Other)>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<VB>::owner::<VE>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<VB>::owner::<VE>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        me: |__this| {
            let __r = VE::me(LvalueRef::bind(VirtualBase::<VB>::owner::<VE>(
                &(__this.as_pointer()),
            )));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
        },
    };
    const __VTABLE_1: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<VE>(c"2VE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<VE>(offset_of_field!(VE, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<VE>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<VD>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<VB>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<VE>(offset_of_field!(VE, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<VE>(offset_of_field!(VE, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        o: |__this| Other::o(LvalueRef::bind(__this.const_cast())),
    };
    const __VTABLE_2: VD_VTable = VD_VTable {
        __type: TypeInfo::of::<VE>(c"2VE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<VE>(offset_of_field!(VE, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<VE>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        me: |__this| {
            let __r = VE::me(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<VE>(offset_of_field!(VE, __base_1)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base_1))
        },
    };
    pub fn me_virtual(this: LvalueRef<VE>) -> Ptr<VE> {
        let __r = VD::me_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1)),
        ));
        (__r).map_non_null(|__p| __p.derived_ptr::<VE>(offset_of_field!(VE, __base_1)))
    }
}
impl VE {
    fn delete_virtual(__p: Ptr<VE>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl VE {
    fn destroy_virtual(this: LvalueRef<VE>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl VE {
    pub fn me(this: LvalueRef<Self>) -> Ptr<VE> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<VE>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<VE>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            VB::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        Other::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        VD::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&VE::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&VE::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&VE::__VTABLE_2));
        field!(this, e).write(field!(_a0, e).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<VE>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<VE>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            VB::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        Other::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        VD::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&VE::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&VE::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&VE::__VTABLE_2));
        field!(this, e).write({ (*_a0.upgrade().deref()).e });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            VB::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        Other::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        VD::constructor_1_base(field_ptr!(this, __base_1), false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&VE::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&VE::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&VE::__VTABLE_2));
        field!(this, e).write(7);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, X, |a| ({ one_1(a.clone(),) }));
    printf!(
        b"%d %d\n",
        { (*a.borrow()).i },
        copies_0.with(|rc| *rc.borrow())
    );
    object!(b, X, |b| ({ two_2(b.clone(), true,) }));
    object!(c, X, |c| ({ two_2(c.clone(), false,) }));
    printf!(
        b"%d %d %d\n",
        { (*b.borrow()).i },
        { (*c.borrow()).i },
        copies_0.with(|rc| *rc.borrow())
    );
    object!(d, X, |d| ({ three_3(d.clone(),) }));
    printf!(
        b"%d %d\n",
        { (*d.borrow()).i },
        copies_0.with(|rc| *rc.borrow())
    );
    object!(e, Agg, |e| ({ agg_4(e.clone(),) }));
    printf!(
        b"%d %d %d\n",
        { (*e.borrow()).a.i },
        { (*e.borrow()).b.i },
        copies_0.with(|rc| *rc.borrow())
    );
    object!(s, Self_, |s| ({ make_5(s.clone(),) }));
    printf!(
        b"%d\n",
        ({ Self_::ok(LvalueRef::bind(s.as_pointer()),) }) as i32
    );
    object!(h, Holder, |h| ({ hold_6(h.clone(),) }));
    {
        temporary!(__tmp_0: Value<Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            ({ ok_7(LvalueRef::bind(h.as_pointer()),) }) as i32,
            ({
                temporary!(__tmp_0, { hold_6(__tmp_0.as_pointer(),) });
                ok_7(LvalueRef::bind(__tmp_0.as_pointer()))
            }) as i32,
            ({
                temporary!(__tmp_1, { hold_6(__tmp_1.as_pointer(),) });
                take_8(ParameterObject::bind(__tmp_1.as_pointer()))
            }) as i32
        )
    };
    let mut l1: i32 = 4 as i32;
    let mut l2: i32 = { which_9(5) };
    let arr: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(
        b"%d %d %d %d %d %d %zu\n",
        g1_10.with(|rc| *rc.borrow()),
        g2_11.with(|rc| *rc.borrow()),
        g3_12.with(|rc| *rc.borrow()),
        l1,
        l2,
        l3_13.with(|rc| *rc.borrow()),
        (::std::mem::size_of::<[i32; 3]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize)
    );
    object!(der, Der::constructor_1());
    let mut cov: Ptr<Cov> = field_ptr!(der.as_pointer(), __base_1);
    let mut cl: Ptr<Cov> = { Cov::clone_virtual(LvalueRef::bind((cov).clone())) };
    printf!(b"%d\n", { Cov::id_virtual(LvalueRef::bind((cl).clone()),) });
    {
        let __p = (cl).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    object!(ve, VE::constructor_1());
    let mut vb: Ptr<VB> = { (*ve.borrow()).__vbase_ptr.clone() };
    printf!(
        b"%d %d\n",
        ({ { VB::me_virtual(LvalueRef::bind((vb).clone()),) } } == { (vb).clone() }) as i32,
        field!({ VB::me_virtual(LvalueRef::bind((vb).clone()),) }, v).read()
    );
    let mut vd: Ptr<VD> = field_ptr!(ve.as_pointer(), __base_1);
    printf!(
        b"%d %d\n",
        ({ { VD::me_virtual(LvalueRef::bind((vd).clone()),) } } == { (vd).clone() }) as i32,
        field!({ VD::me_virtual(LvalueRef::bind((vd).clone()),) }, d).read()
    );
    let mut n: i32 = -1_i32;
    match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || {
        let mut p: Ptr<i32> = Ptr::alloc_array(
            (0..({ checked_array_size_14(n as usize) }))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        );
        p.delete();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"bad")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return 0;
}
thread_local!(
    static l3_13: Value<i32> = Rc::new(RefCell::new(6 as i32));
);
pub fn throwing___throw_bad_alloc_15() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
            std_bad_alloc::constructor_1(__p.clone());
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_array_new_length_16() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
            std_bad_array_new_length::constructor_1(__p.clone());
            __p
        },
        "std::bad_array_new_length",
        [
            ("St20bad_array_new_length", |__p| Box::new(__p)),
            ("St9bad_alloc", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn checked_array_size_14(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_16()
        };
    }
    if ((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_15()
        };
    }
    return n;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = g1_10.with(|_| ());
    let _ = g2_11.with(|_| ());
    let _ = g3_12.with(|_| ());
}
