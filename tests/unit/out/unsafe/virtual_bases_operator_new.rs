#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut last_0: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Base::operator_delete(__p as *mut ::libc::c_void);
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_ptr() as *mut Base;
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut last_0)) = c_malloc(n);
        return *std::cell::LazyCell::force_mut(&mut *&raw mut last_0);
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void) {
        libc::printf(
            c"delete %d\n".as_ptr() as *const libc::c_char,
            ((p) == (*std::cell::LazyCell::force_mut(&mut *&raw mut last_0))) as i32,
        );
        c_free(p);
    }
    pub unsafe fn check(mut b: *const Base) {
        libc::printf(
            c"same %d\n".as_ptr() as *const libc::c_char,
            (({
                let __p = b;
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = __p as *mut Base;
                    let __f = (*__p).__vptr.get().__cast;
                    __f(__p, ::std::any::TypeId::of::<()>()) as *const ::libc::c_void
                }
            }) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_0)).cast_const()))
                as i32,
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.as_ptr() as *const Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct L {
    #[not_assigned]
    pub __vbase_ptr: *mut Base,
    pub __vbase: VirtualBase<Base>,
    pub d: f64,
}
impl L {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<L>(c"1L"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut L;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut L;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Base::operator_delete(__p as *mut ::libc::c_void);
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut L;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl L {
    unsafe fn delete_virtual(__p: *mut L) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl L {
    unsafe fn destroy_virtual(this: LvalueRef<L>) {
        let __p = this.as_ptr() as *mut L;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl L {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<L>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<L>>) {
        let _a0 = _a0.as_ptr() as *const L;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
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
            Base::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L::__VTABLE_0));
        (&raw mut (*this).d).write(1_f64);
    }
}
impl Destructible for L {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut L;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L::__VTABLE_0));
        libc::puts(c"~L".as_ptr());
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct R {
    #[not_assigned]
    pub __vbase_ptr: *mut Base,
    pub __vbase: VirtualBase<Base>,
    pub d: f64,
}
impl R {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<R>(c"1R"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut R;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<R>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut R;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Base::operator_delete(__p as *mut ::libc::c_void);
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut R;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl R {
    unsafe fn delete_virtual(__p: *mut R) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl R {
    unsafe fn destroy_virtual(this: LvalueRef<R>) {
        let __p = this.as_ptr() as *mut R;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl R {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<R>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<R>>) {
        let _a0 = _a0.as_ptr() as *const R;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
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
            Base::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R::__VTABLE_0));
        (&raw mut (*this).d).write(2_f64);
    }
}
impl Destructible for R {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut R;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R::__VTABLE_0));
        libc::puts(c"~R".as_ptr());
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Both {
    #[not_assigned]
    pub __vbase_ptr: *mut Base,
    #[not_assigned]
    pub __vbase: VirtualBase<Base>,
    #[not_assigned]
    pub __vbase_ptr_1: *mut L,
    pub __vbase_1: VirtualBase<L>,
    #[not_assigned]
    pub __vbase_ptr_2: *mut R,
    pub __vbase_2: VirtualBase<R>,
    pub x: i32,
}
impl Both {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut Both;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut L).cast();
            }
            if __type == ::std::any::TypeId::of::<R>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_2) as *mut R).cast();
            }
            if __type == ::std::any::TypeId::of::<(L, Both)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(L, R)>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_2) as *mut R).cast();
            }
            if __type == ::std::any::TypeId::of::<(R, Both)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(R, L)>() {
                return (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut L).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut Both;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Base::operator_delete(__p as *mut ::libc::c_void);
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut Both;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Both {
    unsafe fn delete_virtual(__p: *mut Both) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Both {
    unsafe fn destroy_virtual(this: LvalueRef<Both>) {
        let __p = this.as_ptr() as *mut Both;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Both {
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
        (&raw mut (*this).__vbase_ptr_2).write(VirtualBase::init(
            &raw mut (*this).__vbase_2,
            __complete,
            (*this).__vbase_ptr_2,
        ));
        if __complete {
            Base::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            L::constructor_2_base(
                (*this).__vbase_ptr_1,
                false,
                LvalueRef::bind((*_a0).__vbase_ptr_1),
            );
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_2)).__vbase_ptr).write((*this).__vbase_ptr);
            R::constructor_2_base(
                (*this).__vbase_ptr_2,
                false,
                LvalueRef::bind((*_a0).__vbase_ptr_2),
            );
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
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
        (&raw mut (*this).__vbase_ptr_2).write(VirtualBase::init(
            &raw mut (*this).__vbase_2,
            __complete,
            (*this).__vbase_ptr_2,
        ));
        if __complete {
            Base::constructor_1((*this).__vbase_ptr);
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            L::constructor_1_base((*this).__vbase_ptr_1, false);
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_2)).__vbase_ptr).write((*this).__vbase_ptr);
            R::constructor_1_base((*this).__vbase_ptr_2, false);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).x).write(3);
    }
}
impl Destructible for Both {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Both;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        libc::puts(c"~Both".as_ptr());
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase_2));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Abstract {
    pub __vptr: VPtr<Abstract_VTable>,
}
pub struct Abstract_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Abstract, ::std::any::TypeId) -> *mut (),
    pub copy_assign:
        unsafe fn(LvalueRef<Abstract>, LvalueRef<Const<Abstract>>) -> LvalueRef<Abstract>,
    pub f: unsafe fn(LvalueRef<Abstract>) -> i32,
}
impl Abstract {
    const __VTABLE_0: Abstract_VTable = Abstract_VTable {
        __type: TypeInfo::of::<Abstract>(c"8Abstract"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        copy_assign: |__this, __a0| pure_virtual_call(),
        f: |__this| unsafe { Abstract::f(LvalueRef::bind(__this.as_ptr() as *mut Abstract)) },
    };
    pub unsafe fn copy_assign_virtual(
        this: LvalueRef<Abstract>,
        __a0: LvalueRef<Const<Abstract>>,
    ) -> LvalueRef<Abstract> {
        let __f = (*(this.as_ptr() as *mut Abstract)).__vptr.get().copy_assign;
        __f(this, __a0)
    }
    pub unsafe fn f_virtual(this: LvalueRef<Abstract>) -> i32 {
        let __f = (*(this.as_ptr() as *mut Abstract)).__vptr.get().f;
        __f(this)
    }
}
impl Abstract {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Abstract;
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Abstract>>) {
        let _a0 = _a0.as_ptr() as *const Abstract;
        (&raw mut (*this).__vptr).write(VPtr::new(&Abstract::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Abstract::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Concrete {
    pub __base: Abstract,
    pub v: i32,
}
impl Concrete {
    const __VTABLE_0: Abstract_VTable = Abstract_VTable {
        __type: TypeInfo::of::<Concrete>(c"8Concrete"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Concrete, __base) as *mut Concrete;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Concrete>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        copy_assign: |__this, __a0| unsafe {
            Concrete::operator_assign_1(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *mut Abstract, Concrete, __base)
                        as *mut Concrete,
                ),
                __a0,
            )
        },
        f: |__this| unsafe {
            Concrete::f(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut Abstract,
                Concrete,
                __base
            ) as *mut Concrete))
        },
    };
    pub unsafe fn operator_assign_1_virtual(
        this: LvalueRef<Concrete>,
        __a0: LvalueRef<Const<Abstract>>,
    ) -> LvalueRef<Abstract> {
        Abstract::copy_assign_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *mut Concrete, __base) as *mut Abstract),
            __a0,
        )
    }
    pub unsafe fn f_virtual(this: LvalueRef<Concrete>) -> i32 {
        Abstract::f_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *mut Concrete, __base) as *mut Abstract,
        ))
    }
}
impl Concrete {
    pub unsafe fn operator_assign_1(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<Abstract>>,
    ) -> LvalueRef<Abstract> {
        let this = this.as_ptr() as *mut Concrete;
        let _a0 = _a0.as_ptr() as *const Abstract;
        libc::puts(c"assign".as_ptr());
        return LvalueRef::bind(&mut (*this).__base);
    }
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Concrete;
        return (*this).v;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Concrete>) {
        let _a0 = _a0.as_ptr() as *mut Concrete;
        Abstract::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Concrete::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Abstract::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Concrete::__VTABLE_0));
        (&raw mut (*this).v).write(4);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Concrete>>) {
        let _a0 = _a0.as_ptr() as *const Concrete;
        Abstract::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Concrete::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
pub unsafe fn vari_1(mut n: i32, __args: Box<[VaArg]>) {
    libc::printf(c"vari %d\n".as_ptr() as *const libc::c_char, n);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut b: *mut Both = {
        let __m = Base::operator_new((232_usize) as usize);
        let __p = __m as *mut Both;
        Both::constructor_1(__p);
        __p
    };
    Base::check(virtual_base_ptr!(b, __vbase_ptr) as *const Base);
    let mut l: *mut L = virtual_base_ptr!(b, __vbase_ptr_1) as *mut L;
    Base::check(virtual_base_ptr!(l, __vbase_ptr) as *const Base);
    let mut r: *mut R = virtual_base_ptr!(b, __vbase_ptr_2) as *mut R;
    Base::check(virtual_base_ptr!(r, __vbase_ptr) as *const Base);
    libc::printf(
        c"%g %g %d\n".as_ptr() as *const libc::c_char,
        (*l).d,
        (*r).d,
        (*b).x,
    );
    {
        let __p = r;
        if !__p.is_null() {
            let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    let mut buf: libcc2rs::Aligned<[libc::c_char; 248], libcc2rs::Align16> =
        libcc2rs::Aligned::new([0 as libc::c_char; 248]);
    {
        let mut __tmp_0 = { buf.value.as_mut_ptr() as *mut ::libc::c_void };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[libc::c_char; 248]>()) {
            *byte_0.offset(offset as isize) = (85) as u8;
        }
        (__tmp_0)
    };
    let mut p: *mut Both = {
        let __p: *mut Both = (buf.value.as_mut_ptr() as *mut ::libc::c_void).cast();
        Both::constructor_1(__p);
        __p
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*p).x);
    Both::destroy_virtual(LvalueRef::bind(&raw mut (*p)));
    let mut same: i32 = 1;
    {
        let mut i: usize = ::std::mem::size_of::<Both>();
        'loop_: while (i) < (::std::mem::size_of::<[libc::c_char; 248]>()) {
            'for_body: {
                same &= ((buf.value[i] as i32) == (85)) as i32;
            }
            i.postfix_inc();
        }
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, same);
    object!(c, Concrete::constructor_1());
    object!(d, Concrete::constructor_1());
    d.v = 5;
    Abstract::copy_assign_virtual(
        LvalueRef::bind(&raw mut c.__base),
        LvalueRef::bind(&d.__base),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Concrete::f(LvalueRef::bind(&raw mut c)),
    );
    let mut pm: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Abstract>) -> i32>> =
        MemberFunctionPointer::new(Some(
            Abstract::f_virtual as unsafe fn(LvalueRef<Abstract>) -> i32,
        ));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        pm.call(LvalueRef::bind(&mut c.__base)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const last_0);
}
