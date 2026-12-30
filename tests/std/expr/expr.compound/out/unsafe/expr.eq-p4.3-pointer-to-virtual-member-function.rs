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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct DeclaresVirtual {
    pub __vptr: VPtr<DeclaresVirtual_VTable>,
}
pub struct DeclaresVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut DeclaresVirtual, ::std::any::TypeId) -> *mut (),
    pub run: unsafe fn(LvalueRef<DeclaresVirtual>),
}
impl DeclaresVirtual {
    const __VTABLE_0: DeclaresVirtual_VTable = DeclaresVirtual_VTable {
        __type: TypeInfo::of::<DeclaresVirtual>(c"15DeclaresVirtual"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<DeclaresVirtual>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        run: |__this| unsafe {
            DeclaresVirtual::run(LvalueRef::bind((__this.as_ptr() as *mut DeclaresVirtual)))
        },
    };
    pub unsafe fn run_virtual(this: LvalueRef<DeclaresVirtual>) {
        let __f = (*(this.as_ptr() as *mut DeclaresVirtual)).__vptr.get().run;
        __f(this)
    }
}
impl Polymorphic for DeclaresVirtual {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut DeclaresVirtual) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut DeclaresVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl DeclaresVirtual {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut DeclaresVirtual);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&DeclaresVirtual::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<DeclaresVirtual>>) {
        let _a0 = (_a0.as_ptr() as *const DeclaresVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(&DeclaresVirtual::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<DeclaresVirtual>) {
        let _a0 = (_a0.as_ptr() as *mut DeclaresVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(&DeclaresVirtual::__VTABLE_0));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut first_pmf: MemberFunctionPointer<Option<unsafe fn(LvalueRef<DeclaresVirtual>)>> =
        MemberFunctionPointer::new(Some(
            DeclaresVirtual::run_virtual as unsafe fn(LvalueRef<DeclaresVirtual>),
        ));
    let mut second_pmf: MemberFunctionPointer<Option<unsafe fn(LvalueRef<DeclaresVirtual>)>> =
        MemberFunctionPointer::new(Some(
            DeclaresVirtual::run_virtual as unsafe fn(LvalueRef<DeclaresVirtual>),
        ));
    return (((first_pmf) == (second_pmf)) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
