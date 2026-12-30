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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct DeclaresVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<DeclaresVirtual_VTable>,
}
pub struct DeclaresVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<DeclaresVirtual>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub run: fn(LvalueRef<DeclaresVirtual>),
}
impl DeclaresVirtual {
    const __VTABLE_0: DeclaresVirtual_VTable = DeclaresVirtual_VTable {
        __type: TypeInfo::of::<DeclaresVirtual>(c"15DeclaresVirtual"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<DeclaresVirtual>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        run: |__this| DeclaresVirtual::run(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn run_virtual(this: LvalueRef<DeclaresVirtual>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl Polymorphic for DeclaresVirtual {
    fn dynamic_cast<__D: 'static>(__p: Ptr<DeclaresVirtual>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl DeclaresVirtual {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&DeclaresVirtual::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<DeclaresVirtual>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&DeclaresVirtual::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<DeclaresVirtual>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&DeclaresVirtual::__VTABLE_0));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut first_pmf: MemberFunctionPointer<FnPtr<fn(LvalueRef<DeclaresVirtual>)>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<DeclaresVirtual>)>::new(
            DeclaresVirtual::run_virtual,
        ));
    let mut second_pmf: MemberFunctionPointer<FnPtr<fn(LvalueRef<DeclaresVirtual>)>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<DeclaresVirtual>)>::new(
            DeclaresVirtual::run_virtual,
        ));
    return ((first_pmf == second_pmf) as i32);
}
pub fn __cpp2rust_init_globals() {}
