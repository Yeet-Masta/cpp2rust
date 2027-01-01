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
#[derive(CppRecord)]
pub struct Outer_Lock {
    count_: *mut i32,
}
impl Outer_Lock {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Outer_Visitor {
    pub __vptr: VPtr<Outer_Visitor_VTable>,
}
pub struct Outer_Visitor_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Outer_Visitor, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Outer_Visitor),
    pub __destroy: unsafe fn(*mut Outer_Visitor),
    pub visit: unsafe fn(LvalueRef<Outer_Visitor>, i32) -> i32,
}
impl Outer_Visitor {
    const __VTABLE_0: Outer_Visitor_VTable = Outer_Visitor_VTable {
        __type: TypeInfo::of::<Outer_Visitor>(c"N5Outer7VisitorE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Outer_Visitor>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        visit: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn visit_virtual(this: LvalueRef<Outer_Visitor>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut Outer_Visitor)).__vptr.get().visit;
        __f(this, __a0)
    }
}
impl Outer_Visitor {
    unsafe fn delete_virtual(__p: *mut Outer_Visitor) {
        let __p = (__p as *mut Outer_Visitor);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Outer_Visitor {
    unsafe fn destroy_virtual(this: LvalueRef<Outer_Visitor>) {
        let __p = (this.as_ptr() as *mut Outer_Visitor);
        let __p = (__p as *mut Outer_Visitor);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Outer_Visitor {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Outer_Visitor>>) {
        let _a0 = (_a0.as_ptr() as *const Outer_Visitor);
        (&raw mut (*this).__vptr).write(VPtr::new(&Outer_Visitor::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Outer_Visitor::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Outer_Adder {
    pub __base: Outer_Visitor,
    pub amount: i32,
}
impl Outer_Adder {
    const __VTABLE_0: Outer_Visitor_VTable = Outer_Visitor_VTable {
        __type: TypeInfo::of::<Outer_Adder>(c"N5Outer5AdderE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Outer_Adder, __base) as *mut Outer_Adder);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Outer_Adder>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Outer_Visitor>() {
                return (base_ptr!(__p, __base) as *mut Outer_Visitor).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Outer_Adder, __base) as *mut Outer_Adder);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Outer_Adder, __base) as *mut Outer_Adder);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        visit: |__this, __a0| unsafe {
            Outer_Adder::visit(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Outer_Visitor), Outer_Adder, __base)
                        as *mut Outer_Adder),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn visit_virtual(this: LvalueRef<Outer_Adder>, __a0: i32) -> i32 {
        Outer_Visitor::visit_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut Outer_Adder), __base) as *mut Outer_Visitor),
            ),
            __a0,
        )
    }
}
impl Outer_Adder {
    unsafe fn delete_virtual(__p: *mut Outer_Adder) {
        let __p = (base_ptr!(__p, __base) as *mut Outer_Visitor);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Outer_Adder {
    unsafe fn destroy_virtual(this: LvalueRef<Outer_Adder>) {
        let __p = (this.as_ptr() as *mut Outer_Adder);
        let __p = (base_ptr!(__p, __base) as *mut Outer_Visitor);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Outer_Adder {
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Outer_Adder>>) {
        let _a0 = (_a0.as_ptr() as *const Outer_Adder);
        Outer_Visitor::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Outer_Adder::__VTABLE_0));
        (&raw mut (*this).amount).write((*_a0).amount);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Outer_Adder>) {
        let _a0 = (_a0.as_ptr() as *mut Outer_Adder);
        Outer_Visitor::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Outer_Adder::__VTABLE_0));
        (&raw mut (*this).amount).write((*_a0).amount);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Outer {
    pub count: i32,
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Outer {
    fn default() -> Self {
        unsafe { Outer { count: 0 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut outer: Outer = <Outer>::default();
    {
        object!(lock, (Outer_Lock), |lock| Outer::lock(
            LvalueRef::bind(&raw mut outer),
            lock,
        ));
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (outer.count));
    }
    object!(adder, Outer_Adder::constructor_1(3));
    let visitor: *mut Outer_Visitor = &mut adder.__base;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (outer.count),
        (Outer_Visitor::visit_virtual(LvalueRef::bind(&raw mut (*visitor)), 4)),
    );
    0
}
impl Outer_Lock {
    pub unsafe fn constructor_1(this: *mut Self, mut count: *mut i32) {
        (&raw mut (*this).count_).write(count);
        (*(*this).count_).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<Outer_Lock>) {
        let other = (other.as_ptr() as *mut Outer_Lock);
        (&raw mut (*this).count_).write((*other).count_);
        (*other).count_ = std::ptr::null_mut();
    }
}
impl Outer_Adder {
    pub unsafe fn constructor_1(this: *mut Self, mut amount: i32) {
        Outer_Visitor::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Outer_Adder::__VTABLE_0));
        (&raw mut (*this).amount).write(amount);
    }
}
impl Destructible for Outer_Lock {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Outer_Lock);
        if !((*this).count_).is_null() {
            (*(*this).count_).prefix_dec();
        }
    }
}
impl Outer_Adder {
    pub unsafe fn visit(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = (this.as_ptr() as *mut Outer_Adder);
        return ((value) + ((*this).amount));
    }
}
impl Outer {
    pub unsafe fn lock(this: LvalueRef<Self>, __return: *mut Outer_Lock) {
        let this = (this.as_ptr() as *mut Outer);
        Outer_Lock::constructor_1(__return, (&mut (*this).count as *mut i32));
        return;
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
