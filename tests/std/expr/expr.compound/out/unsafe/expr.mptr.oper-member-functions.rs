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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_object_of_derived_class_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_object_of_derived_class_DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_object_of_derived_class_InheritsValue {
    pub __base: p2_object_of_derived_class_Precedes,
    pub __base_1: p2_object_of_derived_class_DeclaresValue,
    pub own: i32,
}
impl Upcast<p2_object_of_derived_class_Precedes> for p2_object_of_derived_class_InheritsValue {
    unsafe fn upcast(
        __p: *mut p2_object_of_derived_class_InheritsValue,
    ) -> *mut p2_object_of_derived_class_Precedes {
        (base_ptr!(__p, __base) as *mut p2_object_of_derived_class_Precedes)
    }
}
impl Downcast<p2_object_of_derived_class_InheritsValue> for p2_object_of_derived_class_Precedes {
    unsafe fn downcast(
        __p: *mut p2_object_of_derived_class_Precedes,
    ) -> *mut p2_object_of_derived_class_InheritsValue {
        (derived_ptr!(__p, p2_object_of_derived_class_InheritsValue, __base)
            as *mut p2_object_of_derived_class_InheritsValue)
    }
}
impl Upcast<p2_object_of_derived_class_DeclaresValue> for p2_object_of_derived_class_InheritsValue {
    unsafe fn upcast(
        __p: *mut p2_object_of_derived_class_InheritsValue,
    ) -> *mut p2_object_of_derived_class_DeclaresValue {
        (base_ptr!(__p, __base_1) as *mut p2_object_of_derived_class_DeclaresValue)
    }
}
impl Downcast<p2_object_of_derived_class_InheritsValue>
    for p2_object_of_derived_class_DeclaresValue
{
    unsafe fn downcast(
        __p: *mut p2_object_of_derived_class_DeclaresValue,
    ) -> *mut p2_object_of_derived_class_InheritsValue {
        (derived_ptr!(__p, p2_object_of_derived_class_InheritsValue, __base_1)
            as *mut p2_object_of_derived_class_InheritsValue)
    }
}
pub unsafe fn test_0() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_object_of_derived_class_DeclaresValue,
        value
    ) as isize);
    let mut obj: p2_object_of_derived_class_InheritsValue =
        <p2_object_of_derived_class_InheritsValue>::default();
    obj.__base.preceding = 1;
    obj.__base_1.value = 2;
    obj.own = 3;
    assert!(
        ((*(&mut obj.__base_1 as *mut p2_object_of_derived_class_DeclaresValue
            as *mut p2_object_of_derived_class_DeclaresValue)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (2))
    );
    (*(&mut obj.__base_1 as *mut p2_object_of_derived_class_DeclaresValue
        as *mut p2_object_of_derived_class_DeclaresValue)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>()) = 4;
    assert!(((obj.__base_1.value) == (4)));
    assert!(((obj.__base.preceding) == (1)));
    assert!(((obj.own) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_arrow_star_pointer_to_derived_class_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_arrow_star_pointer_to_derived_class_DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_arrow_star_pointer_to_derived_class_InheritsValue {
    pub __base: p3_arrow_star_pointer_to_derived_class_Precedes,
    pub __base_1: p3_arrow_star_pointer_to_derived_class_DeclaresValue,
    pub own: i32,
}
impl Upcast<p3_arrow_star_pointer_to_derived_class_Precedes>
    for p3_arrow_star_pointer_to_derived_class_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p3_arrow_star_pointer_to_derived_class_InheritsValue,
    ) -> *mut p3_arrow_star_pointer_to_derived_class_Precedes {
        (base_ptr!(__p, __base) as *mut p3_arrow_star_pointer_to_derived_class_Precedes)
    }
}
impl Downcast<p3_arrow_star_pointer_to_derived_class_InheritsValue>
    for p3_arrow_star_pointer_to_derived_class_Precedes
{
    unsafe fn downcast(
        __p: *mut p3_arrow_star_pointer_to_derived_class_Precedes,
    ) -> *mut p3_arrow_star_pointer_to_derived_class_InheritsValue {
        (derived_ptr!(
            __p,
            p3_arrow_star_pointer_to_derived_class_InheritsValue,
            __base
        ) as *mut p3_arrow_star_pointer_to_derived_class_InheritsValue)
    }
}
impl Upcast<p3_arrow_star_pointer_to_derived_class_DeclaresValue>
    for p3_arrow_star_pointer_to_derived_class_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p3_arrow_star_pointer_to_derived_class_InheritsValue,
    ) -> *mut p3_arrow_star_pointer_to_derived_class_DeclaresValue {
        (base_ptr!(__p, __base_1) as *mut p3_arrow_star_pointer_to_derived_class_DeclaresValue)
    }
}
impl Downcast<p3_arrow_star_pointer_to_derived_class_InheritsValue>
    for p3_arrow_star_pointer_to_derived_class_DeclaresValue
{
    unsafe fn downcast(
        __p: *mut p3_arrow_star_pointer_to_derived_class_DeclaresValue,
    ) -> *mut p3_arrow_star_pointer_to_derived_class_InheritsValue {
        (derived_ptr!(
            __p,
            p3_arrow_star_pointer_to_derived_class_InheritsValue,
            __base_1
        ) as *mut p3_arrow_star_pointer_to_derived_class_InheritsValue)
    }
}
pub unsafe fn test_1() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p3_arrow_star_pointer_to_derived_class_DeclaresValue,
        value
    ) as isize);
    let mut obj: p3_arrow_star_pointer_to_derived_class_InheritsValue =
        <p3_arrow_star_pointer_to_derived_class_InheritsValue>::default();
    obj.__base.preceding = 1;
    obj.__base_1.value = 2;
    obj.own = 3;
    let mut p: *mut p3_arrow_star_pointer_to_derived_class_InheritsValue =
        (&mut obj as *mut p3_arrow_star_pointer_to_derived_class_InheritsValue);
    assert!(
        ((*(base_ptr!(p, __base_1) as *mut p3_arrow_star_pointer_to_derived_class_DeclaresValue)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (2))
    );
    (*(base_ptr!(p, __base_1) as *mut p3_arrow_star_pointer_to_derived_class_DeclaresValue)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>()) = 4;
    assert!(((obj.__base_1.value) == (4)));
    assert!(((obj.__base.preceding) == (1)));
    assert!(((obj.own) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p6_member_function_call_AccumulatesCalls {
    pub total: i32,
}
impl p6_member_function_call_AccumulatesCalls {
    pub unsafe fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = (this.as_ptr() as *mut p6_member_function_call_AccumulatesCalls);
        (*this).total += amount;
        return (*this).total;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p6_member_function_call_AccumulatesCalls {
    fn default() -> Self {
        unsafe { p6_member_function_call_AccumulatesCalls { total: 0 } }
    }
}
pub unsafe fn test_2() {
    let mut pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p6_member_function_call_AccumulatesCalls>, i32) -> i32>,
    > = MemberFunctionPointer::new(Some(
        p6_member_function_call_AccumulatesCalls::add
            as unsafe fn(LvalueRef<p6_member_function_call_AccumulatesCalls>, i32) -> i32,
    ));
    let mut first: p6_member_function_call_AccumulatesCalls =
        <p6_member_function_call_AccumulatesCalls>::default();
    let mut second: p6_member_function_call_AccumulatesCalls =
        <p6_member_function_call_AccumulatesCalls>::default();
    assert!(((pmf.call(LvalueRef::bind(&mut first), 3,)) == (3)));
    assert!(((first.total) == (3)));
    assert!(((second.total) == (0)));
    let mut p: *mut p6_member_function_call_AccumulatesCalls =
        (&mut second as *mut p6_member_function_call_AccumulatesCalls);
    assert!(((pmf.call(LvalueRef::bind(&mut (*p)), 4,)) == (4)));
    assert!(((first.total) == (3)));
    assert!(((second.total) == (4)));
}
pub static mut base_calls_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut override_calls_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p6_pointer_to_virtual_member_function_DeclaresVirtual {
    pub __vptr: VPtr<p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable>,
}
pub struct p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut p6_pointer_to_virtual_member_function_DeclaresVirtual,
        ::std::any::TypeId,
    ) -> *mut (),
    pub run: unsafe fn(LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>),
}
impl p6_pointer_to_virtual_member_function_DeclaresVirtual {
    const __VTABLE_0: p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable =
        p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<p6_pointer_to_virtual_member_function_DeclaresVirtual>(
                c"N37p6_pointer_to_virtual_member_function15DeclaresVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p6_pointer_to_virtual_member_function_DeclaresVirtual>(
                    )
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            run: |__this| unsafe {
                p6_pointer_to_virtual_member_function_DeclaresVirtual::run(LvalueRef::bind(
                    (__this.as_ptr() as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual),
                ))
            },
        };
    pub unsafe fn run_virtual(
        this: LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>,
    ) {
        let __f = (*(this.as_ptr() as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl Polymorphic for p6_pointer_to_virtual_member_function_DeclaresVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p6_pointer_to_virtual_member_function_DeclaresVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p6_pointer_to_virtual_member_function_DeclaresVirtual {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_3)).prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p6_pointer_to_virtual_member_function_DeclaresVirtual>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p6_pointer_to_virtual_member_function_DeclaresVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_DeclaresVirtual::__VTABLE_0,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p6_pointer_to_virtual_member_function_OverridesVirtual {
    pub __base: p6_pointer_to_virtual_member_function_DeclaresVirtual,
}
impl p6_pointer_to_virtual_member_function_OverridesVirtual {
    const __VTABLE_0: p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable =
        p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<p6_pointer_to_virtual_member_function_OverridesVirtual>(
                c"N37p6_pointer_to_virtual_member_function16OverridesVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    p6_pointer_to_virtual_member_function_OverridesVirtual,
                    __base
                )
                    as *mut p6_pointer_to_virtual_member_function_OverridesVirtual);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p6_pointer_to_virtual_member_function_OverridesVirtual,
                    >()
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<p6_pointer_to_virtual_member_function_DeclaresVirtual>(
                    )
                {
                    return (base_ptr!(__p, __base)
                        as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            run: |__this| unsafe {
                p6_pointer_to_virtual_member_function_OverridesVirtual::run(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr()
                            as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual),
                        p6_pointer_to_virtual_member_function_OverridesVirtual,
                        __base
                    )
                        as *mut p6_pointer_to_virtual_member_function_OverridesVirtual),
                ))
            },
        };
    pub unsafe fn run_virtual(
        this: LvalueRef<p6_pointer_to_virtual_member_function_OverridesVirtual>,
    ) {
        p6_pointer_to_virtual_member_function_DeclaresVirtual::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut p6_pointer_to_virtual_member_function_OverridesVirtual),
                __base
            ) as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual),
        ))
    }
}
impl Upcast<p6_pointer_to_virtual_member_function_DeclaresVirtual>
    for p6_pointer_to_virtual_member_function_OverridesVirtual
{
    unsafe fn upcast(
        __p: *mut p6_pointer_to_virtual_member_function_OverridesVirtual,
    ) -> *mut p6_pointer_to_virtual_member_function_DeclaresVirtual {
        (base_ptr!(__p, __base) as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual)
    }
}
impl Downcast<p6_pointer_to_virtual_member_function_OverridesVirtual>
    for p6_pointer_to_virtual_member_function_DeclaresVirtual
{
    unsafe fn downcast(
        __p: *mut p6_pointer_to_virtual_member_function_DeclaresVirtual,
    ) -> *mut p6_pointer_to_virtual_member_function_OverridesVirtual {
        (derived_ptr!(
            __p,
            p6_pointer_to_virtual_member_function_OverridesVirtual,
            __base
        ) as *mut p6_pointer_to_virtual_member_function_OverridesVirtual)
    }
}
impl Polymorphic for p6_pointer_to_virtual_member_function_OverridesVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p6_pointer_to_virtual_member_function_OverridesVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p =
            (base_ptr!(__p, __base) as *mut p6_pointer_to_virtual_member_function_DeclaresVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p6_pointer_to_virtual_member_function_OverridesVirtual {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p6_pointer_to_virtual_member_function_OverridesVirtual);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut override_calls_4)).prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_1(
            &raw mut (*this).__base,
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p6_pointer_to_virtual_member_function_OverridesVirtual>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p6_pointer_to_virtual_member_function_OverridesVirtual);
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p6_pointer_to_virtual_member_function_OverridesVirtual>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p6_pointer_to_virtual_member_function_OverridesVirtual);
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_OverridesVirtual::__VTABLE_0,
        ));
    }
}
pub unsafe fn test_5() {
    let mut pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>)>,
    > = MemberFunctionPointer::new(Some(
        p6_pointer_to_virtual_member_function_DeclaresVirtual::run_virtual
            as unsafe fn(LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>),
    ));
    object!(
        base,
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_1()
    );
    object!(
        overrider,
        p6_pointer_to_virtual_member_function_OverridesVirtual::constructor_1()
    );
    pmf.call(LvalueRef::bind(&mut base));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_3)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut override_calls_4)) == (0)));
    let ref_: *mut p6_pointer_to_virtual_member_function_DeclaresVirtual = &mut overrider.__base;
    pmf.call(LvalueRef::bind(ref_));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_3)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut override_calls_4)) == (1)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const base_calls_3);
    std::cell::LazyCell::force(&*&raw const override_calls_4);
}
