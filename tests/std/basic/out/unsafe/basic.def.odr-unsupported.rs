#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copyCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct HasConstexprCtor {
    pub m: i32,
}
impl HasConstexprCtor {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) = 0;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).m).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<HasConstexprCtor>>) {
        let o = (o.as_ptr() as *const HasConstexprCtor);
        (&raw mut (*this).m).write((*o).m);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)).prefix_inc();
    }
}
pub static mut ctorCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copyCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut useCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct LifetimeTracked {
    pub uses: i32,
}
impl LifetimeTracked {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2))
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)).prefix_inc();
    }
    pub unsafe fn use_(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const LifetimeTracked);
        (*(&raw const (*this).uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)).prefix_inc();
    }
}
impl Destructible for LifetimeTracked {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut LifetimeTracked);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)).prefix_inc();
    }
}
pub unsafe fn test_5() {
    HasConstexprCtor::reset();
    object!(k, HasConstexprCtor::constructor_1(5));
    let pm: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(HasConstexprCtor, m) as isize);
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return (*(&({
                let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                HasConstexprCtor::constructor_1(&raw mut __v, 5);
                __v
            }) as *const HasConstexprCtor)
                .wrapping_byte_offset(
                    (DataMemberPointer::from_offset(
                        ::std::mem::offset_of!(HasConstexprCtor, m) as isize
                    ))
                    .offset(),
                )
                .cast::<i32>());
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((f.call()) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub static mut derived_calls_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p4_1_pure_virtual_member_pointer_HasPureVirtual {
    pub __vptr: VPtr<p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable>,
}
pub struct p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut p4_1_pure_virtual_member_pointer_HasPureVirtual,
        ::std::any::TypeId,
    ) -> *mut (),
    pub f: unsafe fn(LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>),
}
impl p4_1_pure_virtual_member_pointer_HasPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable =
        p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_member_pointer_HasPureVirtual>(
                c"N32p4_1_pure_virtual_member_pointer14HasPureVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_member_pointer_HasPureVirtual>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            f: |__this| pure_virtual_call(),
        };
    pub unsafe fn f_virtual(this: LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>) {
        let __f = (*(this.as_ptr() as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual))
            .__vptr
            .get()
            .f;
        __f(this)
    }
}
impl Polymorphic for p4_1_pure_virtual_member_pointer_HasPureVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p4_1_pure_virtual_member_pointer_HasPureVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p4_1_pure_virtual_member_pointer_HasPureVirtual {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p4_1_pure_virtual_member_pointer_HasPureVirtual>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_1_pure_virtual_member_pointer_HasPureVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_HasPureVirtual::__VTABLE_0,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    pub __base: p4_1_pure_virtual_member_pointer_HasPureVirtual,
}
impl p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable =
        p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>(
                c"N32p4_1_pure_virtual_member_pointer20OverridesPureVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
                    __base
                )
                    as *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>(
                    )
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_member_pointer_HasPureVirtual>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            f: |__this| unsafe {
                p4_1_pure_virtual_member_pointer_OverridesPureVirtual::f(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual),
                        p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
                        __base
                    )
                        as *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual),
                ))
            },
        };
    pub unsafe fn f_virtual(
        this: LvalueRef<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>,
    ) {
        p4_1_pure_virtual_member_pointer_HasPureVirtual::f_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual),
                __base
            ) as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual),
        ))
    }
}
impl Upcast<p4_1_pure_virtual_member_pointer_HasPureVirtual>
    for p4_1_pure_virtual_member_pointer_OverridesPureVirtual
{
    unsafe fn upcast(
        __p: *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
    ) -> *mut p4_1_pure_virtual_member_pointer_HasPureVirtual {
        (base_ptr!(__p, __base) as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual)
    }
}
impl Downcast<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>
    for p4_1_pure_virtual_member_pointer_HasPureVirtual
{
    unsafe fn downcast(
        __p: *mut p4_1_pure_virtual_member_pointer_HasPureVirtual,
    ) -> *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
        (derived_ptr!(
            __p,
            p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
            __base
        ) as *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual)
    }
}
impl Polymorphic for p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    pub unsafe fn f(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_6)).prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        p4_1_pure_virtual_member_pointer_HasPureVirtual::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_1_pure_virtual_member_pointer_OverridesPureVirtual);
        p4_1_pure_virtual_member_pointer_HasPureVirtual::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_1_pure_virtual_member_pointer_OverridesPureVirtual);
        p4_1_pure_virtual_member_pointer_HasPureVirtual::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_OverridesPureVirtual::__VTABLE_0,
        ));
    }
}
pub unsafe fn test_7() {
    let mut pm: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>)>,
    > = MemberFunctionPointer::new(Some(
        p4_1_pure_virtual_member_pointer_HasPureVirtual::f_virtual
            as unsafe fn(LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>),
    ));
    object!(
        d,
        p4_1_pure_virtual_member_pointer_OverridesPureVirtual::constructor_1()
    );
    let mut p: *mut p4_1_pure_virtual_member_pointer_HasPureVirtual =
        (&mut d.__base as *mut p4_1_pure_virtual_member_pointer_HasPureVirtual);
    pm.call(LvalueRef::bind(&mut (*p)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_6)) == (1)));
}
pub static mut base_calls_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut derived_calls_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p4_1_pure_virtual_qualified_call_HasPureVirtual {
    pub __vptr: VPtr<p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable>,
}
pub struct p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut p4_1_pure_virtual_qualified_call_HasPureVirtual,
        ::std::any::TypeId,
    ) -> *mut (),
    pub f: unsafe fn(LvalueRef<p4_1_pure_virtual_qualified_call_HasPureVirtual>),
}
impl p4_1_pure_virtual_qualified_call_HasPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable =
        p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_qualified_call_HasPureVirtual>(
                c"N32p4_1_pure_virtual_qualified_call14HasPureVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_qualified_call_HasPureVirtual>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            f: |__this| pure_virtual_call(),
        };
    pub unsafe fn f_virtual(this: LvalueRef<p4_1_pure_virtual_qualified_call_HasPureVirtual>) {
        let __f = (*(this.as_ptr() as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual))
            .__vptr
            .get()
            .f;
        __f(this)
    }
}
impl Polymorphic for p4_1_pure_virtual_qualified_call_HasPureVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p4_1_pure_virtual_qualified_call_HasPureVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p4_1_pure_virtual_qualified_call_HasPureVirtual {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p4_1_pure_virtual_qualified_call_HasPureVirtual>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_1_pure_virtual_qualified_call_HasPureVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p4_1_pure_virtual_qualified_call_HasPureVirtual>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_HasPureVirtual::__VTABLE_0,
        ));
    }
}
impl p4_1_pure_virtual_qualified_call_HasPureVirtual {
    pub unsafe fn f(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_8)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    pub __base: p4_1_pure_virtual_qualified_call_HasPureVirtual,
}
impl p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable =
        p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>(
                c"N32p4_1_pure_virtual_qualified_call20OverridesPureVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
                    __base
                )
                    as *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>(
                    )
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_qualified_call_HasPureVirtual>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            f: |__this| unsafe {
                p4_1_pure_virtual_qualified_call_OverridesPureVirtual::f(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual),
                        p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
                        __base
                    )
                        as *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual),
                ))
            },
        };
    pub unsafe fn f_virtual(
        this: LvalueRef<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>,
    ) {
        p4_1_pure_virtual_qualified_call_HasPureVirtual::f_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual),
                __base
            ) as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual),
        ))
    }
}
impl Upcast<p4_1_pure_virtual_qualified_call_HasPureVirtual>
    for p4_1_pure_virtual_qualified_call_OverridesPureVirtual
{
    unsafe fn upcast(
        __p: *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
    ) -> *mut p4_1_pure_virtual_qualified_call_HasPureVirtual {
        (base_ptr!(__p, __base) as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual)
    }
}
impl Downcast<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>
    for p4_1_pure_virtual_qualified_call_HasPureVirtual
{
    unsafe fn downcast(
        __p: *mut p4_1_pure_virtual_qualified_call_HasPureVirtual,
    ) -> *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
        (derived_ptr!(
            __p,
            p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
            __base
        ) as *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual)
    }
}
impl Polymorphic for p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    pub unsafe fn f(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_9)).prefix_inc();
        p4_1_pure_virtual_qualified_call_HasPureVirtual::f(LvalueRef::bind(
            &raw mut (*this).__base,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        p4_1_pure_virtual_qualified_call_HasPureVirtual::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_1_pure_virtual_qualified_call_OverridesPureVirtual);
        p4_1_pure_virtual_qualified_call_HasPureVirtual::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_1_pure_virtual_qualified_call_OverridesPureVirtual);
        p4_1_pure_virtual_qualified_call_HasPureVirtual::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_OverridesPureVirtual::__VTABLE_0,
        ));
    }
}
pub unsafe fn test_10() {
    object!(
        d,
        p4_1_pure_virtual_qualified_call_OverridesPureVirtual::constructor_1()
    );
    let mut p: *mut p4_1_pure_virtual_qualified_call_HasPureVirtual =
        (&mut d.__base as *mut p4_1_pure_virtual_qualified_call_HasPureVirtual);
    p4_1_pure_virtual_qualified_call_HasPureVirtual::f_virtual(LvalueRef::bind(&raw mut (*p)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_9)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_8)) == (1)));
    p4_1_pure_virtual_qualified_call_HasPureVirtual::f(LvalueRef::bind(&raw mut d.__base));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_9)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_8)) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p6_evaluated_binding_is_captured_HasTwoMembers {
    pub a: LifetimeTracked,
    pub b: LifetimeTracked,
}
impl p6_evaluated_binding_is_captured_HasTwoMembers {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p6_evaluated_binding_is_captured_HasTwoMembers>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p6_evaluated_binding_is_captured_HasTwoMembers);
        LifetimeTracked::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        LifetimeTracked::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p6_evaluated_binding_is_captured_HasTwoMembers>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p6_evaluated_binding_is_captured_HasTwoMembers);
        LifetimeTracked::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        LifetimeTracked::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        LifetimeTracked::constructor_1(&raw mut (*this).a);
        LifetimeTracked::constructor_1(&raw mut (*this).b);
    }
}
pub unsafe fn test_11() {
    LifetimeTracked::reset();
    object!(p, (p6_evaluated_binding_is_captured_HasTwoMembers), |p| {
        LifetimeTracked::constructor_1(&raw mut (*p).a);
        LifetimeTracked::constructor_1(&raw mut (*p).b);
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (2)));
    let __decomp_12: *mut p6_evaluated_binding_is_captured_HasTwoMembers = &mut p;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    let mut f: FnPtr<fn()> = lambda!(
        {
            #[copy_constructor(LifetimeTracked::constructor_2)]
            let a: LifetimeTracked = {
                let mut __v: LifetimeTracked = ZeroInitialization::zero_init();
                LifetimeTracked::constructor_2(&raw mut __v, LvalueRef::bind(&(*__decomp_12).a));
                __v
            };
        },
        || {
            LifetimeTracked::use_(LvalueRef::bind(&raw const a));
        }
    );
    let _dtor_f = DestroyGuard::new(&raw mut f);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    f.call();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (1)));
    assert!(((p.a.uses) == (0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_5();
    test_7();
    test_10();
    test_11();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copyCount_0);
    std::cell::LazyCell::force(&*&raw const ctorCount_1);
    std::cell::LazyCell::force(&*&raw const copyCount_2);
    std::cell::LazyCell::force(&*&raw const dtorCount_3);
    std::cell::LazyCell::force(&*&raw const useCount_4);
    std::cell::LazyCell::force(&*&raw const derived_calls_6);
    std::cell::LazyCell::force(&*&raw const base_calls_8);
    std::cell::LazyCell::force(&*&raw const derived_calls_9);
}
