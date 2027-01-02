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
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Node {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Node_VTable>,
    #[offset(8)]
    pub id: i32,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Node>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Node>),
    pub __destroy: fn(Ptr<Node>),
    pub self_: fn(LvalueRef<Node>) -> Ptr<Node>,
    pub ref_: fn(LvalueRef<Node>) -> LvalueRef<Node>,
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| Node::self_(LvalueRef::bind(__this.as_pointer())),
        ref_: |__this| Node::ref_(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn self__virtual(this: LvalueRef<Node>) -> Ptr<Node> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().self_;
        __f(this)
    }
    pub fn ref__virtual(this: LvalueRef<Node>) -> LvalueRef<Node> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().ref_;
        __f(this)
    }
}
impl Node {
    fn delete_virtual(__p: Ptr<Node>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Node {
    fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub fn self_(this: LvalueRef<Self>) -> Ptr<Node> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn ref_(this: LvalueRef<Self>) -> LvalueRef<Node> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
        field!(this, id).write(field!(_a0, id).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
        field!(this, id).write(1);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Plain {
    #[offset(0)]
    pub plain: i32,
}
impl Plain {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Plain {
    fn default() -> Self {
        { Plain { plain: 5 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(104)]
pub struct Left {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Node>,
    #[offset(16)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Node>,
    #[offset(32)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr_1: Ptr<Plain>,
    #[offset(40)]
    #[byte_size(4)]
    pub __vbase_1: VirtualBase<Plain>,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Left_VTable>,
    #[offset(44)]
    pub left: i32,
}
pub struct Left_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Left>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub self_: fn(LvalueRef<Left>) -> Ptr<Left>,
    pub base: fn(LvalueRef<Left>) -> Ptr<Plain>,
}
impl Left {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Left>(c"4Left"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Node>::owner::<Left>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Node>::owner::<Left>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Node>::owner::<Left>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| {
            let __r = Left::self_(LvalueRef::bind(VirtualBase::<Node>::owner::<Left>(
                &(__this.as_pointer()),
            )));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
        },
        ref_: |__this| {
            Node::ref_(LvalueRef::bind(
                (VirtualBase::<Node>::owner::<Left>(&(__this.as_pointer())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
    };
    const __VTABLE_1: Left_VTable = Left_VTable {
        __type: TypeInfo::of::<Left>(c"4Left"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        self_: |__this| Left::self_(LvalueRef::bind(__this.as_pointer())),
        base: |__this| Left::base(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn self__virtual(this: LvalueRef<Left>) -> Ptr<Left> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().self_;
        __f(this)
    }
    pub fn base_virtual(this: LvalueRef<Left>) -> Ptr<Plain> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().base;
        __f(this)
    }
}
impl Left {
    fn delete_virtual(__p: Ptr<Left>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Left {
    fn destroy_virtual(this: LvalueRef<Left>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Left {
    pub fn self_(this: LvalueRef<Self>) -> Ptr<Left> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn base(this: LvalueRef<Self>) -> Ptr<Plain> {
        let this = this.as_pointer();
        return Ptr::<Plain>::null();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Left>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Left>>) {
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
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone()))
                .write(*field!(_a0, __vbase_ptr_1).cloned().upgrade().deref());
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Left::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Left::__VTABLE_1));
        field!(this, left).write(field!(_a0, left).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Left>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Left>) {
        let _a0 = _a0.as_pointer();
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
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr_1.clone() }
                    .upgrade()
                    .deref(),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Left::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Left::__VTABLE_1));
        field!(this, left).write({ (*_a0.upgrade().deref()).left });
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
        if __complete {
            Node::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone())).write(<Plain>::default());
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Left::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Left::__VTABLE_1));
        field!(this, left).write(2);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Right {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Node>,
    #[offset(16)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Node>,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Right_VTable>,
    #[offset(32)]
    pub right: i32,
}
pub struct Right_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Right>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub self_: fn(LvalueRef<Right>) -> Ptr<Right>,
}
impl Right {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Right>(c"5Right"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Node>::owner::<Right>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Node>::owner::<Right>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Node>::owner::<Right>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| {
            let __r = Right::self_(LvalueRef::bind(VirtualBase::<Node>::owner::<Right>(
                &(__this.as_pointer()),
            )));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
        },
        ref_: |__this| {
            Node::ref_(LvalueRef::bind(
                (VirtualBase::<Node>::owner::<Right>(&(__this.as_pointer())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
    };
    const __VTABLE_1: Right_VTable = Right_VTable {
        __type: TypeInfo::of::<Right>(c"5Right"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        self_: |__this| Right::self_(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn self__virtual(this: LvalueRef<Right>) -> Ptr<Right> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().self_;
        __f(this)
    }
}
impl Right {
    fn delete_virtual(__p: Ptr<Right>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Right {
    fn destroy_virtual(this: LvalueRef<Right>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Right {
    pub fn self_(this: LvalueRef<Self>) -> Ptr<Right> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Right>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Right>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Right::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Right::__VTABLE_1));
        field!(this, right).write(field!(_a0, right).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Right>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Right>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Right::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Right::__VTABLE_1));
        field!(this, right).write({ (*_a0.upgrade().deref()).right });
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
            Node::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Right::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Right::__VTABLE_1));
        field!(this, right).write(3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(272)]
pub struct Both {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Node>,
    #[not_assigned]
    #[offset(16)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Node>,
    #[offset(32)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr_1: Ptr<Plain>,
    #[not_assigned]
    #[offset(40)]
    #[byte_size(4)]
    pub __vbase_1: VirtualBase<Plain>,
    #[offset(48)]
    #[byte_size(104)]
    pub __base: Left,
    #[offset(152)]
    #[byte_size(64)]
    pub __base_1: Right,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Both_VTable>,
    #[offset(216)]
    pub both: i32,
}
pub struct Both_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Both>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub ref_: fn(LvalueRef<Both>) -> LvalueRef<Both>,
    pub base: fn(LvalueRef<Both>) -> Ptr<Left>,
}
impl Both {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Node>::owner::<Both>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Left, Both)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(Left, Right)>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Right, Both)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(Right, Left)>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Right, Plain)>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Node>::owner::<Both>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Node>::owner::<Both>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| {
            let __r = Both::self_(LvalueRef::bind(VirtualBase::<Node>::owner::<Both>(
                &(__this.as_pointer()),
            )));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
        },
        ref_: |__this| {
            let __r = Both::ref_(LvalueRef::bind(VirtualBase::<Node>::owner::<Both>(
                &(__this.as_pointer()),
            )));
            LvalueRef::bind(
                (__r.as_pointer()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            )
        },
    };
    const __VTABLE_1: Left_VTable = Left_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Both>(offset_of_field!(Both, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        self_: |__this| {
            let __r = Both::self_(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Both>(offset_of_field!(Both, __base)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base))
        },
        base: |__this| {
            let __r = Both::base(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Both>(offset_of_field!(Both, __base)),
            ));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
        },
    };
    const __VTABLE_2: Right_VTable = Right_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Both>(offset_of_field!(Both, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            None
        },
        self_: |__this| {
            let __r = Both::self_(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Both>(offset_of_field!(Both, __base_1)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base_1))
        },
    };
    const __VTABLE_3: Both_VTable = Both_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        ref_: |__this| Both::ref_(LvalueRef::bind(__this.as_pointer())),
        base: |__this| Both::base(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn self__virtual(this: LvalueRef<Both>) -> Ptr<Both> {
        let __r = Left::self__virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        (__r).map_non_null(|__p| __p.derived_ptr::<Both>(offset_of_field!(Both, __base)))
    }
    pub fn ref__virtual(this: LvalueRef<Both>) -> LvalueRef<Both> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().ref_;
        __f(this)
    }
    pub fn base_virtual(this: LvalueRef<Both>) -> Ptr<Left> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().base;
        __f(this)
    }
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
    pub fn self_(this: LvalueRef<Self>) -> Ptr<Both> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn ref_(this: LvalueRef<Self>) -> LvalueRef<Both> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn base(this: LvalueRef<Self>) -> Ptr<Left> {
        let this = this.as_pointer();
        return field_ptr!(this, __base);
    }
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
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone()))
                .write(*field!(_a0, __vbase_ptr_1).cloned().upgrade().deref());
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        Left::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Right::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Both::__VTABLE_2));
        field!(this, __vptr).write(VPtr::new(&Both::__VTABLE_3));
        field!(this, both).write(field!(_a0, both).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Both>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Both>) {
        let _a0 = _a0.as_pointer();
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
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr_1.clone() }
                    .upgrade()
                    .deref(),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        Left::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Right::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Both::__VTABLE_2));
        field!(this, __vptr).write(VPtr::new(&Both::__VTABLE_3));
        field!(this, both).write({ (*_a0.upgrade().deref()).both });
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
        if __complete {
            Node::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone())).write(<Plain>::default());
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        Left::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Right::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Both::__VTABLE_2));
        field!(this, __vptr).write(VPtr::new(&Both::__VTABLE_3));
        field!(this, both).write(4);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(376)]
pub struct Last {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Node>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Node>,
    #[offset(24)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr_1: Ptr<Plain>,
    #[not_assigned]
    #[offset(32)]
    #[byte_size(4)]
    pub __vbase_1: VirtualBase<Plain>,
    #[offset(40)]
    #[byte_size(272)]
    pub __base: Both,
    #[offset(312)]
    pub last: i32,
}
impl Last {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Node>::owner::<Last>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Both, Last)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(Left, Last)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(Left, Both)>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Left, Right)>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Right, Last)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(Right, Both)>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Right, Left)>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(Right, Plain)>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Node>::owner::<Last>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Node>::owner::<Last>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| {
            let __r = Last::self_(LvalueRef::bind(VirtualBase::<Node>::owner::<Last>(
                &(__this.as_pointer()),
            )));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
        },
        ref_: |__this| {
            let __r = Both::ref_(LvalueRef::bind(
                (VirtualBase::<Node>::owner::<Last>(&(__this.as_pointer())))
                    .map_non_null(|__p| field_ptr!(__p, __base)),
            ));
            LvalueRef::bind(
                (__r.as_pointer()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            )
        },
    };
    const __VTABLE_1: Left_VTable = Left_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<Both>(offset_of_field!(Both, __base))
                .derived_ptr::<Last>(offset_of_field!(Last, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            None
        },
        self_: |__this| {
            let __r = Last::self_(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<Both>(offset_of_field!(Both, __base))
                    .derived_ptr::<Last>(offset_of_field!(Last, __base)),
            ));
            (__r).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
        },
        base: |__this| {
            let __r = Both::base(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Both>(offset_of_field!(Both, __base)),
            ));
            (__r).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
        },
    };
    const __VTABLE_2: Right_VTable = Right_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<Both>(offset_of_field!(Both, __base_1))
                .derived_ptr::<Last>(offset_of_field!(Last, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
                        .clone(),
                ));
            }
            None
        },
        self_: |__this| {
            let __r = Last::self_(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<Both>(offset_of_field!(Both, __base_1))
                    .derived_ptr::<Last>(offset_of_field!(Last, __base)),
            ));
            (__r).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
        },
    };
    const __VTABLE_3: Both_VTable = Both_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Last>(offset_of_field!(Last, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        ref_: |__this| Both::ref_(LvalueRef::bind(__this.as_pointer())),
        base: |__this| Both::base(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn self__virtual(this: LvalueRef<Last>) -> Ptr<Last> {
        let __r = Left::self__virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ));
        (__r).map_non_null(|__p| {
            __p.derived_ptr::<Both>(offset_of_field!(Both, __base))
                .derived_ptr::<Last>(offset_of_field!(Last, __base))
        })
    }
}
impl Last {
    fn delete_virtual(__p: Ptr<Last>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Last {
    fn destroy_virtual(this: LvalueRef<Last>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Last {
    pub fn self_(this: LvalueRef<Self>) -> Ptr<Last> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Last>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Last>>) {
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
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone()))
                .write(*field!(_a0, __vbase_ptr_1).cloned().upgrade().deref());
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        Both::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Last::__VTABLE_0));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Last::__VTABLE_1));
        field!(field!(field!(this, __base), __base_1), __vptr).write(VPtr::new(&Last::__VTABLE_2));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Last::__VTABLE_3));
        field!(this, last).write(field!(_a0, last).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Last>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Last>) {
        let _a0 = _a0.as_pointer();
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
        if __complete {
            Node::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr_1.clone() }
                    .upgrade()
                    .deref(),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        Both::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Last::__VTABLE_0));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Last::__VTABLE_1));
        field!(field!(field!(this, __base), __base_1), __vptr).write(VPtr::new(&Last::__VTABLE_2));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Last::__VTABLE_3));
        field!(this, last).write({ (*_a0.upgrade().deref()).last });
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
        if __complete {
            Node::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr_1.clone())).write(<Plain>::default());
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        Both::constructor_1_base(field_ptr!(this, __base), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Last::__VTABLE_0));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Last::__VTABLE_1));
        field!(field!(field!(this, __base), __base_1), __vptr).write(VPtr::new(&Last::__VTABLE_2));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Last::__VTABLE_3));
        field!(this, last).write(6);
    }
}
pub fn probe_0(mut t: Ptr<Left>) -> i32 {
    return field!(
        field!({ Left::self__virtual(LvalueRef::bind(t),) }, __vbase_ptr).cloned(),
        id
    )
    .read();
}
pub fn probe_1(mut t: Ptr<Right>) -> i32 {
    return field!(
        field!({ Right::self__virtual(LvalueRef::bind(t),) }, __vbase_ptr).cloned(),
        id
    )
    .read();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(last, Last::constructor_1());
    object!(both, Both::constructor_1());
    object!(left, Left::constructor_1());
    {
        temporary!(__tmp_1: Value<Box<[ Ptr< Both > ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<Ptr< Both >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<Both>>> = temporary!(
            __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([
                        field_ptr!(last.as_pointer(), __base),
                        both.as_pointer(),
                    ])))
                )
                .decay(),
                2
            )))
        );
        let __begin1: Value<Ptr<Ptr<Both>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<Both>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut b: Ptr<Both> = (*__begin1.borrow()).read();
            let mut n: Ptr<Node> = (b).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
            let mut l: Ptr<Left> = (b).map_non_null(|__p| field_ptr!(__p, __base));
            let mut r: Ptr<Right> = (b).map_non_null(|__p| field_ptr!(__p, __base_1));
            printf!(
                b"%d %d %d %d ",
                ({ { Node::self__virtual(LvalueRef::bind((n).clone()),) } } == { (n).clone() })
                    as i32,
                field!({ Left::self__virtual(LvalueRef::bind((l).clone()),) }, left).read(),
                field!(
                    { Right::self__virtual(LvalueRef::bind((r).clone()),) },
                    right
                )
                .read(),
                field!({ Both::self__virtual(LvalueRef::bind((b).clone()),) }, both).read()
            );
            printf!(
                b"%d %d ",
                field!(
                    ({ Node::ref__virtual(LvalueRef::bind((n).clone()),) }).as_pointer(),
                    id
                )
                .read(),
                field!(
                    ({ Both::ref__virtual(LvalueRef::bind((b).clone()),) }).as_pointer(),
                    both
                )
                .read()
            );
            printf!(
                b"%d %d %d\n",
                field!({ Left::base_virtual(LvalueRef::bind((l).clone()),) }, plain).read(),
                field!({ Both::base_virtual(LvalueRef::bind((b).clone()),) }, left).read(),
                { { probe_0((l).clone(),) } } + { { probe_1((r).clone(),) } }
            );
        }
    }
    let mut l: Ptr<Left> = left.as_pointer();
    printf!(
        b"%d %d %d\n",
        (({ Left::base_virtual(LvalueRef::bind((l).clone()),) }).is_null()) as i32,
        field!({ Left::self__virtual(LvalueRef::bind((l).clone()),) }, left).read(),
        field!({ Last::self_(LvalueRef::bind(last.as_pointer()),) }, last).read()
    );
    0
}
pub fn __cpp2rust_init_globals() {}
