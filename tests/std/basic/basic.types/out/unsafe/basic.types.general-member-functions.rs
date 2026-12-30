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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
    pub first_calls: i32,
    pub second_calls: i32,
}
impl p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
    pub unsafe fn first(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions);
        (*this).first_calls.prefix_inc();
    }
    pub unsafe fn second(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions);
        (*this).second_calls.prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
    fn default() -> Self {
        unsafe {
            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
                first_calls: 0,
                second_calls: 0,
            }
        }
    }
}
pub unsafe fn test_0() {
    let mut pmf: MemberFunctionPointer<
        Option<
            unsafe fn(
                LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>,
            ),
        >,
    > = MemberFunctionPointer::new(Some(
        p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::second
            as unsafe fn(
                LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>,
            ),
    ));
    let mut bytes: [u8; 16] = [0_u8; 16];
    {
        let mut __tmp_0 = { (bytes.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = {
            ( ( & mut pmf as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> > ) as *const ::libc::c_void )
        };
        if (::std::mem::size_of::<
            MemberFunctionPointer<
                Option<
                    unsafe fn(
                        LvalueRef<
                            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions,
                        >,
                    ),
                >,
            >,
        >()) != 0
        {
            ::std::ptr::copy_nonoverlapping((__tmp_1 ), (__tmp_0 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ))
        }
        (__tmp_0)
    };
    pmf = MemberFunctionPointer::new(Some(
        p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::first
            as unsafe fn(
                LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>,
            ),
    ));
    {
        let mut __tmp_2 = {
            ( ( & mut pmf as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> > ) as *mut ::libc::c_void )
        };
        let mut __tmp_3 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<
            MemberFunctionPointer<
                Option<
                    unsafe fn(
                        LvalueRef<
                            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions,
                        >,
                    ),
                >,
            >,
        >()) != 0
        {
            ::std::ptr::copy_nonoverlapping((__tmp_3 ), (__tmp_2 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ))
        }
        (__tmp_2)
    };
    assert!(
        ((pmf)
            == (MemberFunctionPointer::new(Some(
                p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::second
                    as unsafe fn(
                        LvalueRef<
                            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions,
                        >,
                    )
            ))))
    );
    let mut obj: p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions =
        <p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>::default();
    pmf.call(LvalueRef::bind(&mut obj));
    assert!(((obj.first_calls) == (0)));
    assert!(((obj.second_calls) == (1)));
    let mut null_pmf: MemberFunctionPointer<
        Option<
            unsafe fn(
                LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>,
            ),
        >,
    > = MemberFunctionPointer::null();
    {
        let mut __tmp_4 = { (bytes.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_5 = {
            ( ( & mut null_pmf as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> > ) as *const ::libc::c_void )
        };
        if (::std::mem::size_of::<
            MemberFunctionPointer<
                Option<
                    unsafe fn(
                        LvalueRef<
                            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions,
                        >,
                    ),
                >,
            >,
        >()) != 0
        {
            ::std::ptr::copy_nonoverlapping((__tmp_5 ), (__tmp_4 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ))
        }
        (__tmp_4)
    };
    null_pmf = MemberFunctionPointer::new(Some(
        p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::first
            as unsafe fn(
                LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>,
            ),
    ));
    {
        let mut __tmp_6 = {
            ( ( & mut null_pmf as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> > ) as *mut ::libc::c_void )
        };
        let mut __tmp_7 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<
            MemberFunctionPointer<
                Option<
                    unsafe fn(
                        LvalueRef<
                            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions,
                        >,
                    ),
                >,
            >,
        >()) != 0
        {
            ::std::ptr::copy_nonoverlapping((__tmp_7 ), (__tmp_6 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ))
        }
        (__tmp_6)
    };
    assert!(((null_pmf).is_null()));
}
pub static mut base_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut override_calls_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    pub __vptr: VPtr<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable>,
}
pub struct p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
        ::std::any::TypeId,
    ) -> *mut (),
    pub run: unsafe fn(
        LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
    ),
}
impl p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    const __VTABLE_0:
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable =
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<
                p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
            >(
                c"N54p2_pointer_to_virtual_member_function_bytes_round_trip15DeclaresVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            run: |__this| unsafe {
                p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::run(LvalueRef::bind((__this.as_ptr() as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual )), )
            },
        };
    pub unsafe fn run_virtual(
        this: LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
    ) {
        let __f = (*(this.as_ptr()
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl Polymorphic for p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p =
            (__p as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_1)).prefix_inc();
    }
    pub unsafe fn other(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<
            Const<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::__VTABLE_0,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    pub __base: p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
}
impl p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    const __VTABLE_0:
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable =
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<
                p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual,
            >(
                c"N54p2_pointer_to_virtual_member_function_bytes_round_trip16OverridesVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual, __base) as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual,
                    >()
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
                    >()
                {
                    return (base_ptr!(__p, __base) as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual ).cast();
                }
                ::core::ptr::null_mut()
            },
            run: |__this| unsafe {
                p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual ), p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual, __base) as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual )), )
            },
        };
    pub unsafe fn run_virtual(
        this: LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
    ) {
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual ), __base) as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual )), )
    }
}
impl Upcast<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>
    for p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual
{
    unsafe fn upcast(
        __p: *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual,
    ) -> *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
        (base_ptr!(__p, __base)
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual)
    }
}
impl Downcast<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>
    for p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual
{
    unsafe fn downcast(
        __p: *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
    ) -> *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
        (derived_ptr!(
            __p,
            p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual,
            __base
        ) as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual)
    }
}
impl Polymorphic for p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base)
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut override_calls_2)).prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::constructor_1(
            &raw mut (*this).__base,
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<
            Const<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual);
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual);
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::__VTABLE_0,
        ));
    }
}
pub unsafe fn test_3() {
    let mut pmf: MemberFunctionPointer<
        Option<
            unsafe fn(
                LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
            ),
        >,
    > = MemberFunctionPointer::new(Some(
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::run_virtual
            as unsafe fn(
                LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
            ),
    ));
    let mut bytes: [u8; 16] = [0_u8; 16];
    {
        let mut __tmp_8 = { (bytes.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_9 = {
            ( ( & mut pmf as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual >,)> > ) as *const ::libc::c_void )
        };
        if (::std::mem::size_of::<
            MemberFunctionPointer<
                Option<
                    unsafe fn(
                        LvalueRef<
                            p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
                        >,
                    ),
                >,
            >,
        >()) != 0
        {
            ::std::ptr::copy_nonoverlapping((__tmp_9 ), (__tmp_8 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual >,)> >>() ))
        }
        (__tmp_8)
    };
    pmf = MemberFunctionPointer::new(Some(
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::other
            as unsafe fn(
                LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
            ),
    ));
    {
        let mut __tmp_10 = {
            ( ( & mut pmf as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual >,)> > ) as *mut ::libc::c_void )
        };
        let mut __tmp_11 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<
            MemberFunctionPointer<
                Option<
                    unsafe fn(
                        LvalueRef<
                            p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
                        >,
                    ),
                >,
            >,
        >()) != 0
        {
            ::std::ptr::copy_nonoverlapping((__tmp_11 ), (__tmp_10 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual >,)> >>() ))
        }
        (__tmp_10)
    };
    object!(
        overrider,
        p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::constructor_1()
    );
    let ref_: *mut p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual =
        &mut overrider.__base;
    pmf.call(LvalueRef::bind(ref_));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut base_calls_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut override_calls_2)) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement {
    pub padding: i32,
    pub value: i32,
}
impl p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement {
    pub unsafe fn increment(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement);
        (*this).value.prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers {
    pub data: DataMemberPointer,
    pub function: MemberFunctionPointer<
        Option<
            unsafe fn(
                LvalueRef<p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement>,
            ),
        >,
    >,
}
pub unsafe fn test_4() {
    let mut source: p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers =
        p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers {
            data: DataMemberPointer::from_offset(::std::mem::offset_of!(
                p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement,
                value
            ) as isize),
            function: MemberFunctionPointer::new(Some(
                p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement::increment
                    as unsafe fn(
                        LvalueRef<
                            p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement,
                        >,
                    ),
            )),
        };
    let mut destination: p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers =
        p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers {
            data: DataMemberPointer::null(),
            function: MemberFunctionPointer::null(),
        };
    {
        let mut __tmp_12 = {
            ((&mut destination
                as *mut p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers)
                as *mut ::libc::c_void)
        };
        let mut __tmp_13 = {
            ((&mut source
                as *mut p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<
            p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers,
        >()) != 0
        {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_13),
                (__tmp_12),
                (::std::mem::size_of::<
                    p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers,
                >()),
            )
        }
        (__tmp_12)
    };
    assert!(
        ((destination.data)
            == (DataMemberPointer::from_offset(::std::mem::offset_of!(
                p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement,
                value
            ) as isize)))
    );
    assert!(
        ((destination.function)
            == (MemberFunctionPointer::new(Some(
                p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement::increment
                    as unsafe fn(
                        LvalueRef<
                            p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement,
                        >,
                    )
            ))))
    );
    let mut obj: p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement =
        p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement {
            padding: 1,
            value: 2,
        };
    destination.function.call(LvalueRef::bind(&mut obj));
    assert!(
        ((*(&mut obj
            as *mut p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement)
            .wrapping_byte_offset((destination.data).offset())
            .cast::<i32>())
            == (3))
    );
    assert!(((obj.padding) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
    pub first_calls: i32,
    pub second_calls: i32,
}
impl p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
    pub unsafe fn first(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions );
        (*this).first_calls.prefix_inc();
    }
    pub unsafe fn second(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions );
        (*this).second_calls.prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
    fn default() -> Self {
        unsafe {
            p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
                first_calls: 0,
                second_calls: 0,
            }
        }
    }
}
pub unsafe fn test_5() {
    let mut source : MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > = MemberFunctionPointer::new ( Some(p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions::second as unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)) ) ;
    let mut destination : MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > = MemberFunctionPointer::new ( Some(p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions::first as unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)) ) ;
    {
        let mut __tmp_14 = {
            ( ( & mut destination as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > ) as *mut ::libc::c_void )
        };
        let mut __tmp_15 = {
            ( ( & mut source as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > ) as *const ::libc::c_void )
        };
        if (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> >>() ) != 0 { ::std::ptr::copy_nonoverlapping((__tmp_15 ), (__tmp_14 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> >>() )) }
        (__tmp_14)
    };
    assert!(((destination) == (source)));
    let mut obj: p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions =
        <p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions>::default(
        );
    destination.call(LvalueRef::bind(&mut obj));
    assert!(((obj.first_calls) == (0)));
    assert!(((obj.second_calls) == (1)));
    let mut null_source : MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > = MemberFunctionPointer::null() ;
    {
        let mut __tmp_16 = {
            ( ( & mut destination as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > ) as *mut ::libc::c_void )
        };
        let mut __tmp_17 = {
            ( ( & mut null_source as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > ) as *const ::libc::c_void )
        };
        if (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> >>() ) != 0 { ::std::ptr::copy_nonoverlapping((__tmp_17 ), (__tmp_16 ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> >>() )) }
        (__tmp_16)
    };
    assert!(((destination).is_null()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_3();
    test_4();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const base_calls_1);
    std::cell::LazyCell::force(&*&raw const override_calls_2);
}
