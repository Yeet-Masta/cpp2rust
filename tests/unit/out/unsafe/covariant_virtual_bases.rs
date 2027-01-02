#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Node {
    pub __vptr: VPtr<Node_VTable>,
    pub id: i32,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Node, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Node),
    pub __destroy: unsafe fn(*mut Node),
    pub self_: unsafe fn(LvalueRef<Node>) -> *mut Node,
    pub ref_: unsafe fn(LvalueRef<Node>) -> LvalueRef<Node>,
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| unsafe { Node::self_(LvalueRef::bind(__this.as_ptr() as *mut Node)) },
        ref_: |__this| unsafe { Node::ref_(LvalueRef::bind(__this.as_ptr() as *mut Node)) },
    };
    pub unsafe fn self__virtual(this: LvalueRef<Node>) -> *mut Node {
        let __f = (*(this.as_ptr() as *mut Node)).__vptr.get().self_;
        __f(this)
    }
    pub unsafe fn ref__virtual(this: LvalueRef<Node>) -> LvalueRef<Node> {
        let __f = (*(this.as_ptr() as *mut Node)).__vptr.get().ref_;
        __f(this)
    }
}
impl Node {
    unsafe fn delete_virtual(__p: *mut Node) {
        let __p = __p as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Node {
    unsafe fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = this.as_ptr() as *mut Node;
        let __p = __p as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub unsafe fn self_(this: LvalueRef<Self>) -> *mut Node {
        let this = this.as_ptr() as *mut Node;
        return this;
    }
    pub unsafe fn ref_(this: LvalueRef<Self>) -> LvalueRef<Node> {
        let this = this.as_ptr() as *mut Node;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.as_ptr() as *const Node;
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
        (&raw mut (*this).id).write((*_a0).id);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
        (&raw mut (*this).id).write(1);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Plain {
    pub plain: i32,
}
impl Plain {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Plain {
    fn default() -> Self {
        unsafe { Plain { plain: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Left {
    #[not_assigned]
    pub __vbase_ptr: *mut Node,
    pub __vbase: VirtualBase<Node>,
    #[not_assigned]
    pub __vbase_ptr_1: *mut Plain,
    pub __vbase_1: VirtualBase<Plain>,
    pub __vptr: VPtr<Left_VTable>,
    pub left: i32,
}
pub struct Left_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Left, ::std::any::TypeId) -> *mut (),
    pub self_: unsafe fn(LvalueRef<Left>) -> *mut Left,
    pub base: unsafe fn(LvalueRef<Left>) -> *mut Plain,
}
impl Left {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Left>(c"4Left"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Left;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut Plain).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Left;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Left;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| unsafe {
            let __r = Left::self_(LvalueRef::bind(VirtualBase::<Node>::owner(
                (__this.as_ptr() as *mut Node) as *mut _,
            ) as *mut Left));
            virtual_base_ptr!(__r, __vbase_ptr) as *mut Node
        },
        ref_: |__this| unsafe {
            Node::ref_(LvalueRef::bind(virtual_base_ptr!(
                VirtualBase::<Node>::owner((__this.as_ptr() as *mut Node) as *mut _) as *mut Left,
                __vbase_ptr
            ) as *mut Node))
        },
    };
    const __VTABLE_1: Left_VTable = Left_VTable {
        __type: TypeInfo::of::<Left>(c"4Left"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        self_: |__this| unsafe { Left::self_(LvalueRef::bind(__this.as_ptr() as *mut Left)) },
        base: |__this| unsafe { Left::base(LvalueRef::bind(__this.as_ptr() as *mut Left)) },
    };
    pub unsafe fn self__virtual(this: LvalueRef<Left>) -> *mut Left {
        let __f = (*(this.as_ptr() as *mut Left)).__vptr.get().self_;
        __f(this)
    }
    pub unsafe fn base_virtual(this: LvalueRef<Left>) -> *mut Plain {
        let __f = (*(this.as_ptr() as *mut Left)).__vptr.get().base;
        __f(this)
    }
}
impl Left {
    unsafe fn delete_virtual(__p: *mut Left) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Left {
    unsafe fn destroy_virtual(this: LvalueRef<Left>) {
        let __p = this.as_ptr() as *mut Left;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Left {
    pub unsafe fn self_(this: LvalueRef<Self>) -> *mut Left {
        let this = this.as_ptr() as *mut Left;
        return this;
    }
    pub unsafe fn base(this: LvalueRef<Self>) -> *mut Plain {
        let this = this.as_ptr() as *mut Left;
        return std::ptr::null_mut();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Left>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Left>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Left;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(*(*_a0).__vbase_ptr_1);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Left::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Left::__VTABLE_1));
        (&raw mut (*this).left).write((*_a0).left);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Left>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Left>) {
        let _a0 = _a0.as_ptr() as *mut Left;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(*(*_a0).__vbase_ptr_1);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Left::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Left::__VTABLE_1));
        (&raw mut (*this).left).write((*_a0).left);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_1((*this).__vbase_ptr);
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(<Plain>::default());
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Left::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Left::__VTABLE_1));
        (&raw mut (*this).left).write(2);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Right {
    #[not_assigned]
    pub __vbase_ptr: *mut Node,
    pub __vbase: VirtualBase<Node>,
    pub __vptr: VPtr<Right_VTable>,
    pub right: i32,
}
pub struct Right_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Right, ::std::any::TypeId) -> *mut (),
    pub self_: unsafe fn(LvalueRef<Right>) -> *mut Right,
}
impl Right {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Right>(c"5Right"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Right;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Right;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Right;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| unsafe {
            let __r = Right::self_(LvalueRef::bind(VirtualBase::<Node>::owner(
                (__this.as_ptr() as *mut Node) as *mut _,
            ) as *mut Right));
            virtual_base_ptr!(__r, __vbase_ptr) as *mut Node
        },
        ref_: |__this| unsafe {
            Node::ref_(LvalueRef::bind(virtual_base_ptr!(
                VirtualBase::<Node>::owner((__this.as_ptr() as *mut Node) as *mut _) as *mut Right,
                __vbase_ptr
            ) as *mut Node))
        },
    };
    const __VTABLE_1: Right_VTable = Right_VTable {
        __type: TypeInfo::of::<Right>(c"5Right"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        self_: |__this| unsafe { Right::self_(LvalueRef::bind(__this.as_ptr() as *mut Right)) },
    };
    pub unsafe fn self__virtual(this: LvalueRef<Right>) -> *mut Right {
        let __f = (*(this.as_ptr() as *mut Right)).__vptr.get().self_;
        __f(this)
    }
}
impl Right {
    unsafe fn delete_virtual(__p: *mut Right) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Right {
    unsafe fn destroy_virtual(this: LvalueRef<Right>) {
        let __p = this.as_ptr() as *mut Right;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Right {
    pub unsafe fn self_(this: LvalueRef<Self>) -> *mut Right {
        let this = this.as_ptr() as *mut Right;
        return this;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Right>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Right>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Right;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Right::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Right::__VTABLE_1));
        (&raw mut (*this).right).write((*_a0).right);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Right>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Right>) {
        let _a0 = _a0.as_ptr() as *mut Right;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Right::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Right::__VTABLE_1));
        (&raw mut (*this).right).write((*_a0).right);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Node::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Right::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Right::__VTABLE_1));
        (&raw mut (*this).right).write(3);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Both {
    #[not_assigned]
    pub __vbase_ptr: *mut Node,
    #[not_assigned]
    pub __vbase: VirtualBase<Node>,
    #[not_assigned]
    pub __vbase_ptr_1: *mut Plain,
    #[not_assigned]
    pub __vbase_1: VirtualBase<Plain>,
    pub __base: Left,
    pub __base_1: Right,
    pub __vptr: VPtr<Both_VTable>,
    pub both: i32,
}
pub struct Both_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Both, ::std::any::TypeId) -> *mut (),
    pub ref_: unsafe fn(LvalueRef<Both>) -> LvalueRef<Both>,
    pub base: unsafe fn(LvalueRef<Both>) -> *mut Left,
}
impl Both {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Both;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return (base_ptr!(__p, __base) as *mut Left).cast();
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut Plain).cast();
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return (base_ptr!(__p, __base_1) as *mut Right).cast();
            }
            if __type == ::std::any::TypeId::of::<(Left, Both)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(Left, Right)>() {
                return (base_ptr!(__p, __base_1) as *mut Right).cast();
            }
            if __type == ::std::any::TypeId::of::<(Right, Both)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(Right, Left)>() {
                return (base_ptr!(__p, __base) as *mut Left).cast();
            }
            if __type == ::std::any::TypeId::of::<(Right, Plain)>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut Plain).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Both;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Both;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| unsafe {
            let __r = Both::self_(LvalueRef::bind(VirtualBase::<Node>::owner(
                (__this.as_ptr() as *mut Node) as *mut _,
            ) as *mut Both));
            virtual_base_ptr!(__r, __vbase_ptr) as *mut Node
        },
        ref_: |__this| unsafe {
            let __r = Both::ref_(LvalueRef::bind(VirtualBase::<Node>::owner(
                (__this.as_ptr() as *mut Node) as *mut _,
            ) as *mut Both));
            LvalueRef::bind(virtual_base_ptr!(__r.as_ptr() as *mut Both, __vbase_ptr) as *mut Node)
        },
    };
    const __VTABLE_1: Left_VTable = Left_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Both, __base) as *mut Both;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return (base_ptr!(__p, __base_1) as *mut Right).cast();
            }
            ::core::ptr::null_mut()
        },
        self_: |__this| unsafe {
            let __r =
                Both::self_(LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *mut Left, Both, __base) as *mut Both,
                ));
            base_ptr!(__r, __base) as *mut Left
        },
        base: |__this| unsafe {
            let __r =
                Both::base(LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *mut Left, Both, __base) as *mut Both,
                ));
            virtual_base_ptr!(__r, __vbase_ptr_1) as *mut Plain
        },
    };
    const __VTABLE_2: Right_VTable = Right_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Both, __base_1) as *mut Both;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return (base_ptr!(__p, __base) as *mut Left).cast();
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut Plain).cast();
            }
            ::core::ptr::null_mut()
        },
        self_: |__this| unsafe {
            let __r = Both::self_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut Right,
                Both,
                __base_1
            ) as *mut Both));
            base_ptr!(__r, __base_1) as *mut Right
        },
    };
    const __VTABLE_3: Both_VTable = Both_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        ref_: |__this| unsafe { Both::ref_(LvalueRef::bind(__this.as_ptr() as *mut Both)) },
        base: |__this| unsafe { Both::base(LvalueRef::bind(__this.as_ptr() as *mut Both)) },
    };
    pub unsafe fn self__virtual(this: LvalueRef<Both>) -> *mut Both {
        let __r = Left::self__virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *mut Both, __base) as *mut Left,
        ));
        derived_ptr!(__r, Both, __base) as *mut Both
    }
    pub unsafe fn ref__virtual(this: LvalueRef<Both>) -> LvalueRef<Both> {
        let __f = (*(this.as_ptr() as *mut Both)).__vptr.get().ref_;
        __f(this)
    }
    pub unsafe fn base_virtual(this: LvalueRef<Both>) -> *mut Left {
        let __f = (*(this.as_ptr() as *mut Both)).__vptr.get().base;
        __f(this)
    }
}
impl Both {
    unsafe fn delete_virtual(__p: *mut Both) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Both {
    unsafe fn destroy_virtual(this: LvalueRef<Both>) {
        let __p = this.as_ptr() as *mut Both;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Both {
    pub unsafe fn self_(this: LvalueRef<Self>) -> *mut Both {
        let this = this.as_ptr() as *mut Both;
        return this;
    }
    pub unsafe fn ref_(this: LvalueRef<Self>) -> LvalueRef<Both> {
        let this = this.as_ptr() as *mut Both;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn base(this: LvalueRef<Self>) -> *mut Left {
        let this = this.as_ptr() as *mut Both;
        return &mut (*this).__base as *mut Left;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Both>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Both>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Both;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(*(*_a0).__vbase_ptr_1);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        Left::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Right::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Both::__VTABLE_2));
        (&raw mut (*this).__vptr).write(VPtr::new(&Both::__VTABLE_3));
        (&raw mut (*this).both).write((*_a0).both);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Both>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Both>) {
        let _a0 = _a0.as_ptr() as *mut Both;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(*(*_a0).__vbase_ptr_1);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        Left::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Right::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Both::__VTABLE_2));
        (&raw mut (*this).__vptr).write(VPtr::new(&Both::__VTABLE_3));
        (&raw mut (*this).both).write((*_a0).both);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_1((*this).__vbase_ptr);
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(<Plain>::default());
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        Left::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Right::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Both::__VTABLE_2));
        (&raw mut (*this).__vptr).write(VPtr::new(&Both::__VTABLE_3));
        (&raw mut (*this).both).write(4);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Last {
    #[not_assigned]
    pub __vbase_ptr: *mut Node,
    #[not_assigned]
    pub __vbase: VirtualBase<Node>,
    #[not_assigned]
    pub __vbase_ptr_1: *mut Plain,
    #[not_assigned]
    pub __vbase_1: VirtualBase<Plain>,
    pub __base: Both,
    pub last: i32,
}
impl Last {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Last;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return (base_ptr!(__p, __base) as *mut Both).cast();
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return (base_ptr!(__p, __base.__base) as *mut Left).cast();
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut Plain).cast();
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return (base_ptr!(__p, __base.__base_1) as *mut Right).cast();
            }
            if __type == ::std::any::TypeId::of::<(Both, Last)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(Left, Last)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(Left, Both)>() {
                return (base_ptr!(__p, __base) as *mut Both).cast();
            }
            if __type == ::std::any::TypeId::of::<(Left, Right)>() {
                return (base_ptr!(__p, __base.__base_1) as *mut Right).cast();
            }
            if __type == ::std::any::TypeId::of::<(Right, Last)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(Right, Both)>() {
                return (base_ptr!(__p, __base) as *mut Both).cast();
            }
            if __type == ::std::any::TypeId::of::<(Right, Left)>() {
                return (base_ptr!(__p, __base.__base) as *mut Left).cast();
            }
            if __type == ::std::any::TypeId::of::<(Right, Plain)>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut Plain).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Last;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Node>::owner(__this as *mut _) as *mut Last;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        self_: |__this| unsafe {
            let __r = Last::self_(LvalueRef::bind(VirtualBase::<Node>::owner(
                (__this.as_ptr() as *mut Node) as *mut _,
            ) as *mut Last));
            virtual_base_ptr!(__r, __vbase_ptr) as *mut Node
        },
        ref_: |__this| unsafe {
            let __r = Both::ref_(LvalueRef::bind(base_ptr!(
                VirtualBase::<Node>::owner((__this.as_ptr() as *mut Node) as *mut _) as *mut Last,
                __base
            ) as *mut Both));
            LvalueRef::bind(virtual_base_ptr!(__r.as_ptr() as *mut Both, __vbase_ptr) as *mut Node)
        },
    };
    const __VTABLE_1: Left_VTable = Left_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Last, __base.__base) as *mut Last;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return (base_ptr!(__p, __base) as *mut Both).cast();
            }
            if __type == ::std::any::TypeId::of::<Right>() {
                return (base_ptr!(__p, __base.__base_1) as *mut Right).cast();
            }
            ::core::ptr::null_mut()
        },
        self_: |__this| unsafe {
            let __r = Last::self_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut Left,
                Last,
                __base.__base
            ) as *mut Last));
            base_ptr!(__r, __base.__base) as *mut Left
        },
        base: |__this| unsafe {
            let __r =
                Both::base(LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *mut Left, Both, __base) as *mut Both,
                ));
            virtual_base_ptr!(__r, __vbase_ptr_1) as *mut Plain
        },
    };
    const __VTABLE_2: Right_VTable = Right_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Last, __base.__base_1) as *mut Last;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return (base_ptr!(__p, __base) as *mut Both).cast();
            }
            if __type == ::std::any::TypeId::of::<Left>() {
                return (base_ptr!(__p, __base.__base) as *mut Left).cast();
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut Plain).cast();
            }
            ::core::ptr::null_mut()
        },
        self_: |__this| unsafe {
            let __r = Last::self_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut Right,
                Last,
                __base.__base_1
            ) as *mut Last));
            base_ptr!(__r, __base.__base_1) as *mut Right
        },
    };
    const __VTABLE_3: Both_VTable = Both_VTable {
        __type: TypeInfo::of::<Last>(c"4Last"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Last, __base) as *mut Last;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Last>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        ref_: |__this| unsafe { Both::ref_(LvalueRef::bind(__this.as_ptr() as *mut Both)) },
        base: |__this| unsafe { Both::base(LvalueRef::bind(__this.as_ptr() as *mut Both)) },
    };
    pub unsafe fn self__virtual(this: LvalueRef<Last>) -> *mut Last {
        let __r = Left::self__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut Last,
            __base.__base
        ) as *mut Left));
        derived_ptr!(__r, Last, __base.__base) as *mut Last
    }
}
impl Last {
    unsafe fn delete_virtual(__p: *mut Last) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Last {
    unsafe fn destroy_virtual(this: LvalueRef<Last>) {
        let __p = this.as_ptr() as *mut Last;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Last {
    pub unsafe fn self_(this: LvalueRef<Self>) -> *mut Last {
        let this = this.as_ptr() as *mut Last;
        return this;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Last>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Last>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Last;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(*(*_a0).__vbase_ptr_1);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        Both::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Last::__VTABLE_0));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Last::__VTABLE_1));
        (&raw mut (*this).__base.__base_1.__vptr).write(VPtr::new(&Last::__VTABLE_2));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Last::__VTABLE_3));
        (&raw mut (*this).last).write((*_a0).last);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Last>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Last>) {
        let _a0 = _a0.as_ptr() as *mut Last;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(*(*_a0).__vbase_ptr_1);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        Both::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Last::__VTABLE_0));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Last::__VTABLE_1));
        (&raw mut (*this).__base.__base_1.__vptr).write(VPtr::new(&Last::__VTABLE_2));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Last::__VTABLE_3));
        (&raw mut (*this).last).write((*_a0).last);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            Node::constructor_1((*this).__vbase_ptr);
        }
        if __complete {
            ((*this).__vbase_ptr_1).write(<Plain>::default());
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        Both::constructor_1_base(&raw mut (*this).__base, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Last::__VTABLE_0));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Last::__VTABLE_1));
        (&raw mut (*this).__base.__base_1.__vptr).write(VPtr::new(&Last::__VTABLE_2));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Last::__VTABLE_3));
        (&raw mut (*this).last).write(6);
    }
}
pub unsafe fn probe_0(mut t: *mut Left) -> i32 {
    return (*(*Left::self__virtual(LvalueRef::bind(&raw mut (*t)))).__vbase_ptr).id;
}
pub unsafe fn probe_1(mut t: *mut Right) -> i32 {
    return (*(*Right::self__virtual(LvalueRef::bind(&raw mut (*t)))).__vbase_ptr).id;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(last, Last::constructor_1());
    object!(both, Both::constructor_1());
    object!(left, Left::constructor_1());
    {
        temporary!(__tmp_1: [ *mut Both ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<*mut Both> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*mut Both> = temporary!(
            __tmp_0 = CxxInitializerList::new(
                temporary!(__tmp_1 = [&mut last.__base as *mut Both, &mut both as *mut Both,])
                    as *const *mut Both,
                2
            )
        );
        let mut __begin1: *const *mut Both = (*__range1).begin();
        let mut __end1: *const *mut Both = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut b: *mut Both = *__begin1;
            let mut n: *mut Node = virtual_base_ptr!(b, __vbase_ptr) as *mut Node;
            let mut l: *mut Left = base_ptr!(b, __base) as *mut Left;
            let mut r: *mut Right = base_ptr!(b, __base_1) as *mut Right;
            libc::printf(
                c"%d %d %d %d ".as_ptr() as *const libc::c_char,
                ((Node::self__virtual(LvalueRef::bind(&raw mut (*n)))) == (n)) as i32,
                (*Left::self__virtual(LvalueRef::bind(&raw mut (*l)))).left,
                (*Right::self__virtual(LvalueRef::bind(&raw mut (*r)))).right,
                (*Both::self__virtual(LvalueRef::bind(&raw mut (*b)))).both,
            );
            libc::printf(
                c"%d %d ".as_ptr() as *const libc::c_char,
                (*((Node::ref__virtual(LvalueRef::bind(&raw mut (*n)))).as_ptr() as *mut Node)).id,
                (*((Both::ref__virtual(LvalueRef::bind(&raw mut (*b)))).as_ptr() as *mut Both))
                    .both,
            );
            libc::printf(
                c"%d %d %d\n".as_ptr() as *const libc::c_char,
                (*Left::base_virtual(LvalueRef::bind(&raw mut (*l)))).plain,
                (*Both::base_virtual(LvalueRef::bind(&raw mut (*b)))).left,
                (probe_0(l)) + (probe_1(r)),
            );
        }
    }
    let mut l: *mut Left = &mut left as *mut Left;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((Left::base_virtual(LvalueRef::bind(&raw mut (*l)))).is_null()) as i32,
        (*Left::self__virtual(LvalueRef::bind(&raw mut (*l)))).left,
        (*Last::self_(LvalueRef::bind(&raw mut last))).last,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
