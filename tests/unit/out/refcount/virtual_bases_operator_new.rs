extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static last_0: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Base::operator_delete(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Base {
    fn delete_virtual(__p: Ptr<Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base {
    fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub fn operator_new(mut n: usize) -> AnyPtr {
        last_0.with(|rc| *rc.borrow_mut() = libcc2rs::c_malloc(n));
        return (*last_0.with(Value::clone).borrow()).clone();
    }
    pub fn operator_delete(mut p: AnyPtr) {
        printf!(
            b"delete %d\n",
            ({ (p).clone() } == { (*last_0.with(Value::clone).borrow()).clone() }) as i32
        );
        libcc2rs::c_free((p).clone());
    }
    pub fn check(mut b: Ptr<Base>) {
        printf!(
            b"same %d\n",
            ({
                {
                    let __p = (b).clone();
                    if __p.is_null() {
                        AnyPtr::default()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(__p.clone(), ::std::any::TypeId::of::<()>())
                            .map_or(AnyPtr::default(), |__r| *__r.downcast().unwrap())
                    }
                }
            } == { (*last_0.with(Value::clone).borrow()).clone() }) as i32
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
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
#[byte_size(56)]
pub struct L {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base>,
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<Base>,
    #[offset(16)]
    pub d: f64,
}
impl L {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<L>(c"1L"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base>::owner::<L>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base>::owner::<L>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Base::operator_delete(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base>::owner::<L>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl L {
    fn delete_virtual(__p: Ptr<L>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl L {
    fn destroy_virtual(this: LvalueRef<L>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl L {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<L>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<L>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&L::__VTABLE_0));
        field!(this, d).write(field!(_a0, d).read());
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
            Base::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&L::__VTABLE_0));
        field!(this, d).write(1_f64);
    }
}
impl Destructible for L {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&L::__VTABLE_0));
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~L")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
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
#[byte_size(56)]
pub struct R {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base>,
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<Base>,
    #[offset(16)]
    pub d: f64,
}
impl R {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<R>(c"1R"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base>::owner::<R>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<R>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base>::owner::<R>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Base::operator_delete(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base>::owner::<R>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl R {
    fn delete_virtual(__p: Ptr<R>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl R {
    fn destroy_virtual(this: LvalueRef<R>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl R {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<R>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<R>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&R::__VTABLE_0));
        field!(this, d).write(field!(_a0, d).read());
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
            Base::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&R::__VTABLE_0));
        field!(this, d).write(2_f64);
    }
}
impl Destructible for R {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&R::__VTABLE_0));
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~R")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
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
#[byte_size(232)]
pub struct Both {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<Base>,
    #[offset(16)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr_1: Ptr<L>,
    #[offset(24)]
    #[byte_size(56)]
    pub __vbase_1: VirtualBase<L>,
    #[offset(80)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr_2: Ptr<R>,
    #[offset(88)]
    #[byte_size(56)]
    pub __vbase_2: VirtualBase<R>,
    #[offset(144)]
    pub x: i32,
}
impl Both {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base>::owner::<Both>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<R>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_2.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(L, Both)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(L, R)>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_2.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(R, Both)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(R, L)>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base>::owner::<Both>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Base::operator_delete(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base>::owner::<Both>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Both {
    fn delete_virtual(__p: Ptr<Both>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Both {
    fn destroy_virtual(this: LvalueRef<Both>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Both {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Both>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Both>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        field!(this, __vbase_ptr_2).write(VirtualBase::init(
            field_ptr!(this, __vbase_2),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_2.clone()),
        ));
        if __complete {
            Base::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        if __complete {
            (field_ptr!(
                this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            L::constructor_2_base(
                this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
                false,
                LvalueRef::bind(field!(_a0, __vbase_ptr_1).cloned()),
            );
        }
        if __complete {
            (field_ptr!(
                this.clone().with(|__s| __s.__vbase_ptr_2.clone()),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            R::constructor_2_base(
                this.clone().with(|__s| __s.__vbase_ptr_2.clone()),
                false,
                LvalueRef::bind(field!(_a0, __vbase_ptr_2).cloned()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(this, x).write(field!(_a0, x).read());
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
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        field!(this, __vbase_ptr_2).write(VirtualBase::init(
            field_ptr!(this, __vbase_2),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_2.clone()),
        ));
        if __complete {
            Base::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        if __complete {
            (field_ptr!(
                this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            L::constructor_1_base(this.clone().with(|__s| __s.__vbase_ptr_1.clone()), false);
        }
        if __complete {
            (field_ptr!(
                this.clone().with(|__s| __s.__vbase_ptr_2.clone()),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            R::constructor_1_base(this.clone().with(|__s| __s.__vbase_ptr_2.clone()), false);
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(this, x).write(3);
    }
}
impl Destructible for Both {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~Both")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase_2)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase_1)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Abstract {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Abstract_VTable>,
}
pub struct Abstract_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Abstract>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub copy_assign: fn(LvalueRef<Abstract>, LvalueRef<Const<Abstract>>) -> LvalueRef<Abstract>,
    pub f: fn(LvalueRef<Abstract>) -> i32,
}
impl Abstract {
    const __VTABLE_0: Abstract_VTable = Abstract_VTable {
        __type: TypeInfo::of::<Abstract>(c"8Abstract"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        copy_assign: |__this, __a0| pure_virtual_call(),
        f: |__this| Abstract::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn copy_assign_virtual(
        this: LvalueRef<Abstract>,
        __a0: LvalueRef<Const<Abstract>>,
    ) -> LvalueRef<Abstract> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().copy_assign;
        __f(this, __a0)
    }
    pub fn f_virtual(this: LvalueRef<Abstract>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Abstract {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Abstract>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Abstract::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Abstract::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct Concrete {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Abstract,
    #[offset(8)]
    pub v: i32,
}
impl Concrete {
    const __VTABLE_0: Abstract_VTable = Abstract_VTable {
        __type: TypeInfo::of::<Concrete>(c"8Concrete"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Concrete>(offset_of_field!(Concrete, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Concrete>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        copy_assign: |__this, __a0| {
            Concrete::operator_assign_1(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<Concrete>(offset_of_field!(Concrete, __base)),
                ),
                __a0,
            )
        },
        f: |__this| {
            Concrete::f(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Concrete>(offset_of_field!(Concrete, __base)),
            ))
        },
    };
    pub fn operator_assign_1_virtual(
        this: LvalueRef<Concrete>,
        __a0: LvalueRef<Const<Abstract>>,
    ) -> LvalueRef<Abstract> {
        Abstract::copy_assign_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn f_virtual(this: LvalueRef<Concrete>) -> i32 {
        Abstract::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Concrete {
    pub fn operator_assign_1(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<Abstract>>,
    ) -> LvalueRef<Abstract> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"assign")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, v).read();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Concrete>) {
        let _a0 = _a0.as_pointer();
        Abstract::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Concrete::__VTABLE_0));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Abstract::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Concrete::__VTABLE_0));
        field!(this, v).write(4);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Concrete>>) {
        let _a0 = _a0.const_cast();
        Abstract::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Concrete::__VTABLE_0));
        field!(this, v).write(field!(_a0, v).read());
    }
}
pub fn vari_1(mut n: i32, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    printf!(b"vari %d\n", n);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut b: Ptr<Both> = {
        let __m = { Base::operator_new((232_usize) as usize) };
        let __p = __m.offset(0).reinterpret_cast::<Both>();
        Both::constructor_1(__p.clone());
        __p
    };
    {
        Base::check((b).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
    };
    let mut l: Ptr<L> = (b).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()));
    {
        Base::check((l).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
    };
    let mut r: Ptr<R> = (b).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_2.clone()));
    {
        Base::check((r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
    };
    printf!(
        b"%g %g %d\n",
        field!(l, d).read(),
        field!(r, d).read(),
        field!(b, x).read()
    );
    {
        let __p = (r).clone();
        if !__p.is_null() {
            let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    let buf: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..248).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { (buf.decay()).to_any() };
        (__tmp_0).memset((85) as u8, ::std::mem::size_of::<[i8; 248]>());
        (__tmp_0).clone()
    };
    let mut p: Ptr<Both> = {
        let __p = ((buf.decay()).to_any()).reinterpret_cast::<Both>();
        Both::constructor_1(__p.clone());
        __p
    };
    printf!(b"%d\n", field!(p, x).read());
    {
        Both::destroy_virtual(LvalueRef::bind((p).clone()))
    };
    let mut same: i32 = 1;
    {
        let mut i: usize = 232usize;
        'loop_: while i < ::std::mem::size_of::<[i8; 248]>() {
            'for_body: {
                same &= (((*buf.borrow())[(i) as usize] as i32) == 85) as i32;
            }
            i.postfix_inc();
        }
    }
    printf!(b"%d\n", same);
    object!(c, Concrete::constructor_1());
    object!(d, Concrete::constructor_1());
    (*d.borrow_mut()).v = 5;
    Abstract::copy_assign_virtual(
        LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),
        LvalueRef::bind(field_ptr!(d.as_pointer(), __base)),
    );
    printf!(b"%d\n", { Concrete::f(LvalueRef::bind(c.as_pointer()),) });
    let mut pm: MemberFunctionPointer<FnPtr<fn(LvalueRef<Abstract>) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Abstract>) -> i32>::new(
            Abstract::f_virtual,
        ));
    printf!(b"%d\n", {
        pm.call(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)))
    });
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = last_0.with(|_| ());
}
