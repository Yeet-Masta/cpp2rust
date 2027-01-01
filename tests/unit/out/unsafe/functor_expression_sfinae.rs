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
pub struct prio_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_2_ {
    pub __base: EmptyBase<prio_1_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_1_ {
    pub __base: EmptyBase<prio_0_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_16_ {
    pub __base: EmptyBase<prio_15_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_15_ {
    pub __base: EmptyBase<prio_14_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_14_ {
    pub __base: EmptyBase<prio_13_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_13_ {
    pub __base: EmptyBase<prio_12_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_12_ {
    pub __base: EmptyBase<prio_11_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_11_ {
    pub __base: EmptyBase<prio_10_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_10_ {
    pub __base: EmptyBase<prio_9_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_9_ {
    pub __base: EmptyBase<prio_8_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_8_ {
    pub __base: EmptyBase<prio_7_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_7_ {
    pub __base: EmptyBase<prio_6_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_6_ {
    pub __base: EmptyBase<prio_5_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_5_ {
    pub __base: EmptyBase<prio_4_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_4_ {
    pub __base: EmptyBase<prio_3_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct prio_3_ {
    pub __base: EmptyBase<prio_2_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    __empty: EmptyObject,
}
impl anon_0 {
    pub unsafe fn operator_call_1_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<hm_int__int__item>>,
    ) -> LvalueRef<Const<hm_int__int__item>> {
        let this = this.as_ptr() as *const anon_0;
        let v = v.as_ptr() as *const hm_int__int__item;
        return LvalueRef::bind(v);
    }
    pub unsafe fn operator_call_1_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        v: RvalueRef<pr_int__int_>,
    ) -> RvalueRef<pr_int__int_> {
        let this = this.as_ptr() as *const anon_0;
        let v = v.as_ptr() as *mut pr_int__int_;
        return RvalueRef::bind(v);
    }
    pub unsafe fn operator_call_1_struct_pr_int__int__ref(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<pr_int__int_>,
    ) -> LvalueRef<pr_int__int_> {
        let this = this.as_ptr() as *const anon_0;
        let v = v.as_ptr() as *mut pr_int__int_;
        return LvalueRef::bind(v);
    }
    pub unsafe fn operator_call_2_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        mut v: *mut pr_int__int_,
    ) -> LvalueRef<pr_int__int_> {
        let this = this.as_ptr() as *const anon_0;
        return LvalueRef::bind(&mut (*v));
    }
    pub unsafe fn operator_call_2_int__int__int_(
        this: LvalueRef<Const<Self>>,
        mut v: Option<unsafe fn(i32, i32) -> i32>,
    ) -> Option<unsafe fn(i32, i32) -> i32> {
        let this = this.as_ptr() as *const anon_0;
        return v;
    }
}
pub static mut deref_1: std::cell::LazyCell<anon_0> =
    std::cell::LazyCell::new(|| unsafe { <anon_0>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_2 {
    __empty: EmptyObject,
}
impl anon_2 {
    unsafe fn impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>,
        >,
        mut _a1: prio_2_,
        v: RvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>;
        let v = v.as_ptr() as *mut pr_int__int_;
        return (*a).call(LvalueRef::bind(
            &(*((anon_0::operator_call_1_struct_pr_int__int_(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut deref_1)),
                ),
                RvalueRef::bind(v),
            ))
            .as_ptr() as *mut pr_int__int_)),
        ));
    }
    unsafe fn impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>,
        >,
        mut _a1: prio_2_,
        v: LvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>;
        let v = v.as_ptr() as *mut pr_int__int_;
        return (*a).call(LvalueRef::bind(
            &(*((anon_0::operator_call_1_struct_pr_int__int__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut deref_1)),
                ),
                LvalueRef::bind(v),
            ))
            .as_ptr() as *mut pr_int__int_)),
        ));
    }
    unsafe fn impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>,
        >,
        mut _a1: prio_2_,
        v: RvalueRef<*mut pr_int__int_>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>;
        let v = v.as_ptr() as *mut *mut pr_int__int_;
        return (*a).call(LvalueRef::bind(
            &(*((anon_0::operator_call_2_struct_pr_int__int_(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut deref_1)),
                ),
                *v,
            ))
            .as_ptr() as *mut pr_int__int_)),
        ));
    }
    unsafe fn impl_1_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
                >,
            >,
        >,
        mut _a1: prio_2_,
        v: LvalueRef<Const<hm_int__int__item>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *const MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
            >;
        let v = v.as_ptr() as *const hm_int__int__item;
        return LvalueRef::bind(
            ((*a).call(LvalueRef::bind(
                &(*((anon_0::operator_call_1_const_struct_hm_int__int__item_ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut deref_1)),
                    ),
                    LvalueRef::bind(v),
                ))
                .as_ptr() as *const hm_int__int__item)),
            )))
            .as_ptr() as *const i32,
        );
    }
    unsafe fn impl_1_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
                >,
            >,
        >,
        mut _a1: prio_2_,
        v: LvalueRef<Const<hm_int__int__item>>,
    ) -> pr_int__int_ {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *const MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
            >;
        let v = v.as_ptr() as *const hm_int__int__item;
        return (*a).call(LvalueRef::bind(
            &(*((anon_0::operator_call_1_const_struct_hm_int__int__item_ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut deref_1)),
                ),
                LvalueRef::bind(v),
            ))
            .as_ptr() as *const hm_int__int__item)),
        ));
    }
    unsafe fn impl_2_int_pr_int__int__ptr_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<DataMemberPointer>,
        mut _a1: prio_1_,
        v: RvalueRef<pr_int__int_>,
    ) -> RvalueRef<i32> {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr() as *mut DataMemberPointer;
        let v = v.as_ptr() as *mut pr_int__int_;
        return RvalueRef::bind(
            &mut (*(&mut (*((anon_0::operator_call_1_struct_pr_int__int_(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut deref_1)),
                ),
                RvalueRef::bind(v),
            ))
            .as_ptr() as *mut pr_int__int_)) as *mut pr_int__int_)
                .wrapping_byte_offset((*a).offset())
                .cast::<i32>()),
        );
    }
    unsafe fn impl_3_int__ref__int__int__int_int(
        this: LvalueRef<Const<Self>>,
        a: Option<unsafe fn(i32, i32) -> i32>,
        mut _a1: prio_0_,
        ds_2: RvalueRef<i32>,
        ds_3: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let ds_2 = ds_2.as_ptr() as *mut i32;
        let ds_3 = ds_3.as_ptr() as *mut i32;
        return {
            let __callee = anon_0::operator_call_2_int__int__int_(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut deref_1)),
                ),
                a,
            );
            let _arg0: i32 = *ds_2;
            let _arg1: i32 = *ds_3;
            __callee.unwrap()(_arg0, _arg1)
        };
    }
    pub unsafe fn operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>,
        >,
        ds: RvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>;
        let ds = ds.as_ptr() as *mut pr_int__int_;
        return   anon_2::impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( a ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()  , RvalueRef ::bind ( ds ) , )   ;
    }
    pub unsafe fn operator_call_4_int_pr_int__int__ptr_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<DataMemberPointer>,
        ds: RvalueRef<pr_int__int_>,
    ) -> RvalueRef<i32> {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr() as *mut DataMemberPointer;
        let ds = ds.as_ptr() as *mut pr_int__int_;
        return RvalueRef ::bind (    (anon_2::impl_2_int_pr_int__int__ptr_struct_pr_int__int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( a ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()) . __base ).cast_mut().cast::<prio_1_ >()  , RvalueRef ::bind ( ds ) , ) ).as_ptr() as *mut i32     ) ;
    }
    pub unsafe fn operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>,
        >,
        ds: LvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>;
        let ds = ds.as_ptr() as *mut pr_int__int_;
        return   anon_2::impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref ( LvalueRef::bind(this ) , RvalueRef ::bind ( a ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()  , LvalueRef ::bind ( ds ) , )   ;
    }
    pub unsafe fn operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>,
        >,
        ds: RvalueRef<*mut pr_int__int_>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32>>;
        let ds = ds.as_ptr() as *mut *mut pr_int__int_;
        return   anon_2::impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr ( LvalueRef::bind(this ) , RvalueRef ::bind ( a ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()  , RvalueRef ::bind ( ds ) , )   ;
    }
    pub unsafe fn operator_call_4_int__ref__int__int__int_int(
        this: LvalueRef<Const<Self>>,
        a: Option<unsafe fn(i32, i32) -> i32>,
        ds_1: RvalueRef<i32>,
        ds_2: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_2;
        let ds_1 = ds_1.as_ptr() as *mut i32;
        let ds_2 = ds_2.as_ptr() as *mut i32;
        return {
            let _ds_2: *mut i32 = ds_1;
            let _ds_3: *mut i32 = ds_2;
            anon_2::impl_3_int__ref__int__int__int_int ( LvalueRef::bind(this ) , a ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()) . __base ).cast_mut().cast::<prio_1_ >()) . __base ).cast_mut().cast::<prio_0_ >()  , RvalueRef ::bind ( _ds_2 ) , RvalueRef ::bind ( _ds_3 ) , )
        };
    }
    pub unsafe fn operator_call_4_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
                >,
            >,
        >,
        ds: LvalueRef<Const<hm_int__int__item>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *const MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
            >;
        let ds = ds.as_ptr() as *const hm_int__int__item;
        return LvalueRef ::bind (    (anon_2::impl_1_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( a ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()  , LvalueRef ::bind ( ds ) , ) ).as_ptr() as *const i32     ) ;
    }
    pub unsafe fn operator_call_4_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
                >,
            >,
        >,
        ds: LvalueRef<Const<hm_int__int__item>>,
    ) -> pr_int__int_ {
        let this = this.as_ptr() as *const anon_2;
        let a = a.as_ptr()
            as *const MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
            >;
        let ds = ds.as_ptr() as *const hm_int__int__item;
        return   anon_2::impl_1_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( a ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()  , LvalueRef ::bind ( ds ) , )   ;
    }
}
pub static mut invoke_3: std::cell::LazyCell<anon_2> =
    std::cell::LazyCell::new(|| unsafe { <anon_2>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_4 {
    __empty: EmptyObject,
}
impl anon_4 {
    pub unsafe fn impl_1_struct_hm_int__int_(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<hm_int__int_>>,
        mut _a1: prio_1_,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_4;
        let v = v.as_ptr() as *const hm_int__int_;
        return hm_int__int_::len(LvalueRef::bind(&raw const (*v)));
    }
    pub unsafe fn impl_2_int(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<i32>>,
        mut _a1: prio_0_,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_4;
        let _a0 = _a0.as_ptr() as *const i32;
        return -1_i32;
    }
    pub unsafe fn operator_call_3_struct_hm_int__int_(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<hm_int__int_>>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_4;
        let v = v.as_ptr() as *const hm_int__int_;
        return   anon_4::impl_1_struct_hm_int__int_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( v ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()) . __base ).cast_mut().cast::<prio_1_ >()  , )   ;
    }
    pub unsafe fn operator_call_3_int(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.as_ptr() as *const anon_4;
        let v = v.as_ptr() as *const i32;
        return   anon_4::impl_2_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( v ) ,  *(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&(*(&raw const *&<prio_16_ >::default() . __base ).cast_mut().cast::<prio_15_ >()) . __base ).cast_mut().cast::<prio_14_ >()) . __base ).cast_mut().cast::<prio_13_ >()) . __base ).cast_mut().cast::<prio_12_ >()) . __base ).cast_mut().cast::<prio_11_ >()) . __base ).cast_mut().cast::<prio_10_ >()) . __base ).cast_mut().cast::<prio_9_ >()) . __base ).cast_mut().cast::<prio_8_ >()) . __base ).cast_mut().cast::<prio_7_ >()) . __base ).cast_mut().cast::<prio_6_ >()) . __base ).cast_mut().cast::<prio_5_ >()) . __base ).cast_mut().cast::<prio_4_ >()) . __base ).cast_mut().cast::<prio_3_ >()) . __base ).cast_mut().cast::<prio_2_ >()) . __base ).cast_mut().cast::<prio_1_ >()) . __base ).cast_mut().cast::<prio_0_ >()  , )   ;
    }
}
pub static mut len_5: std::cell::LazyCell<anon_4> =
    std::cell::LazyCell::new(|| unsafe { <anon_4>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pr_int__int_ {
    pub first: i32,
    pub second: i32,
}
impl pr_int__int_ {
    pub unsafe fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const pr_int__int_;
        return ((*this).first) + ((*this).second);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ {
    pub it: *const hm_int__int__item,
    pub f: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
    >,
}
impl mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        it: LvalueRef<Const<*const hm_int__int__item>>,
        mut f: MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
        >,
    ) {
        let it = it.as_ptr() as *const *const hm_int__int__item;
        (&raw mut (*this).it).write(*it);
        (&raw mut (*this).f).write(f);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> pr_int__int_ {
        let this =  this.as_ptr() as *const mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_  ;
        return {
            let _a: *const MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
            > = &(*this).f;
            let _ds: *const hm_int__int__item = &(*(*this).it);
            anon_2 :: operator_call_4_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut invoke_3)) ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _ds ) , )
        };
    }
    pub unsafe fn operator_inc(
        this: LvalueRef<Self>,
    ) -> LvalueRef<mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_>
    {
        let this =  this.as_ptr() as *mut mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_  ;
        (*this).it.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ {
    pub it: *const hm_int__int__item,
    pub f: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
    >,
}
impl mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        it: LvalueRef<Const<*const hm_int__int__item>>,
        mut f: MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
        >,
    ) {
        let it = it.as_ptr() as *const *const hm_int__int__item;
        (&raw mut (*this).it).write(*it);
        (&raw mut (*this).f).write(f);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =  this.as_ptr() as *const mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_  ;
        return LvalueRef ::bind ( & ( * ((  { let _a: *const MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<hm_int__int__item >>,) -> LvalueRef<Const<i32 >>> >  = & ( * this ) . f ; let _ds: *const hm_int__int__item  = & ( * ( * this ) . it ) ; anon_2 :: operator_call_4_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut invoke_3)) ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _ds ) , ) }   ).as_ptr() as *const i32 ) ) ) ;
    }
    pub unsafe fn operator_inc(
        this: LvalueRef<Self>,
    ) -> LvalueRef<mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_>
    {
        let this =  this.as_ptr() as *mut mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_  ;
        (*this).it.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl hm_int__int_ {
    pub unsafe fn constructor_2_1(this: *mut Self, o: LvalueRef<Const<hm_int__int_>>, mut c: i32) {
        let o = o.as_ptr() as *const hm_int__int_;
        (&raw mut (*this).items).write([<hm_int__int__item>::default(); 4]);
        (&raw mut (*this).n).write(0);
        let mut it : mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ = hm_int__int_::iter ( LvalueRef::bind(&raw const ( * o ) ) , ) ;
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (c) {
                'for_body: {
                    let mut p : pr_int__int_ = mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ;
                    {
                        let _k: i32 = p.first;
                        let _v: i32 = p.second;
                        hm_int__int_::add(LvalueRef::bind(this), _k, _v)
                    };
                }
                {
                    i.postfix_inc();
                    mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ :: operator_inc ( LvalueRef::bind(&raw mut it ) , )
                };
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct hm_int__int__item {
    pub key: i32,
    pub value: i32,
}
impl hm_int__int__item {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> pr_int__int_ {
        let this = this.as_ptr() as *const hm_int__int__item;
        return pr_int__int_ {
            first: (*this).key,
            second: (*this).value,
        };
    }
    pub unsafe fn k(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const hm_int__int__item;
        return LvalueRef::bind(&(*this).key);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct hm_int__int_ {
    pub items: [hm_int__int__item; 4],
    pub n: i32,
}
impl hm_int__int_ {
    pub unsafe fn add(this: LvalueRef<Self>, mut k: i32, mut v: i32) {
        let this = this.as_ptr() as *mut hm_int__int_;
        (*this).items[((*this).n.postfix_inc()) as usize] = hm_int__int__item { key: k, value: v };
    }
    pub unsafe fn iter(
        this: LvalueRef<Const<Self>>,
    ) -> mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ {
        let this = this.as_ptr() as *const hm_int__int_;
        return {
            temporary!(__tmp_0: *const hm_int__int__item = ZeroInitialization::zero_init());
            {
                let mut __v: mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_  = ZeroInitialization::zero_init();
                mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_::constructor_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_0 = ( * this ) . items .as_ptr() ) ), MemberFunctionPointer::new ( Some(hm_int__int__item::get as unsafe fn(LvalueRef<Const<hm_int__int__item >>,) -> pr_int__int_ ) ) ) ;
                __v
            }
        };
    }
    pub unsafe fn keys(
        this: LvalueRef<Const<Self>>,
    ) -> mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ {
        let this = this.as_ptr() as *const hm_int__int_;
        return {
            temporary!(__tmp_1: *const hm_int__int__item = ZeroInitialization::zero_init());
            {
                let mut __v: mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_  = ZeroInitialization::zero_init();
                mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_::constructor_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = ( * this ) . items .as_ptr() ) ), MemberFunctionPointer::new ( Some(hm_int__int__item::k as unsafe fn(LvalueRef<Const<hm_int__int__item >>,) -> LvalueRef<Const<i32 >>) ) ) ;
                __v
            }
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn len(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const hm_int__int_;
        return (*this).n;
    }
}
impl Default for hm_int__int_ {
    fn default() -> Self {
        unsafe {
            hm_int__int_ {
                items: [<hm_int__int__item>::default(); 4],
                n: 0,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Sub {
    pub __base: hm_int__int_,
}
impl Sub {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Sub>>) {
        let o = o.as_ptr() as *const Sub;
        hm_int__int_::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*o).__base),
            (*o).__base.n,
        );
    }
}
impl Default for Sub {
    fn default() -> Self {
        unsafe {
            Sub {
                __base: <hm_int__int_>::default(),
            }
        }
    }
}
pub unsafe fn plain_6(mut a: i32, mut b: i32) -> i32 {
    return ((a) * (10)) + (b);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: hm_int__int_ = <hm_int__int_>::default();
    hm_int__int_::add(LvalueRef::bind(&raw mut m), 1, 2);
    hm_int__int_::add(LvalueRef::bind(&raw mut m), 3, 4);
    object!(c, hm_int__int_::constructor_2_1(LvalueRef::bind(&m), 2));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        c.n,
        c.items[(1) as usize].key,
        c.items[(1) as usize].value,
    );
    let mut k: mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ =
        hm_int__int_::keys(LvalueRef::bind(&raw const c));
    mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_::operator_inc(
        LvalueRef::bind(&raw mut k),
    );
    libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ :: operator_deref ( LvalueRef::bind(&raw const k ) , ) ).as_ptr() as *const i32 )     , ) ;
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            anon_4::operator_call_3_struct_hm_int__int_(
                LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut len_5))),
                LvalueRef::bind(&c),
            ),
            {
                temporary!(__tmp_2 = 5);
                anon_4::operator_call_3_int(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut len_5)),
                    ),
                    LvalueRef::bind(&mut __tmp_2),
                )
            },
        )
    };
    {
        temporary!(__tmp_3: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<pr_int__int_ >>,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_4: pr_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: DataMemberPointer = ZeroInitialization::zero_init());
        temporary!(__tmp_6: pr_int__int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(
                    __tmp_3 = MemberFunctionPointer::new(Some(
                        pr_int__int_::total as unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32
                    ))
                );
                temporary!(
                    __tmp_4 = pr_int__int_ {
                        first: 5,
                        second: 6,
                    }
                );
                anon_2::operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int_(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut invoke_3)),
                    ),
                    RvalueRef::bind(&mut __tmp_3),
                    RvalueRef::bind(&mut __tmp_4),
                )
            },
            *(({
                temporary!(
                    __tmp_5 = DataMemberPointer::from_offset(::std::mem::offset_of!(
                        pr_int__int_,
                        second
                    ) as isize)
                );
                temporary!(
                    __tmp_6 = pr_int__int_ {
                        first: 5,
                        second: 6,
                    }
                );
                anon_2::operator_call_4_int_pr_int__int__ptr_struct_pr_int__int_(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut invoke_3)),
                    ),
                    RvalueRef::bind(&mut __tmp_5),
                    RvalueRef::bind(&mut __tmp_6),
                )
            })
            .as_ptr() as *mut i32),
        )
    };
    let mut q: pr_int__int_ = pr_int__int_ {
        first: 7,
        second: 8,
    };
    {
        temporary!(__tmp_7: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<pr_int__int_ >>,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_8: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<pr_int__int_ >>,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut pr_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(
                    __tmp_7 = MemberFunctionPointer::new(Some(
                        pr_int__int_::total as unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32
                    ))
                );
                anon_2::operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut invoke_3)),
                    ),
                    RvalueRef::bind(&mut __tmp_7),
                    LvalueRef::bind(&mut q),
                )
            },
            {
                temporary!(
                    __tmp_8 = MemberFunctionPointer::new(Some(
                        pr_int__int_::total as unsafe fn(LvalueRef<Const<pr_int__int_>>) -> i32
                    ))
                );
                temporary!(__tmp_9 = &mut q as *mut pr_int__int_);
                anon_2::operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut invoke_3)),
                    ),
                    RvalueRef::bind(&mut __tmp_8),
                    RvalueRef::bind(&mut __tmp_9),
                )
            },
            {
                temporary!(__tmp_10 = 4);
                temporary!(__tmp_11 = 2);
                anon_2::operator_call_4_int__ref__int__int__int_int(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut invoke_3)),
                    ),
                    Some(plain_6 as unsafe fn(i32, i32) -> i32),
                    RvalueRef::bind(&mut __tmp_10),
                    RvalueRef::bind(&mut __tmp_11),
                )
            },
        )
    };
    let mut s: Sub = <Sub>::default();
    hm_int__int_::add(LvalueRef::bind(&raw mut s.__base), 8, 9);
    object!(t, Sub::constructor_2(LvalueRef::bind(&s)));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        t.__base.n,
        t.__base.items[(0) as usize].value,
    );
    {
        temporary!(__tmp_13: mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ = ZeroInitialization::zero_init());
        temporary!(__tmp_12: pr_int__int_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   pr_int__int_::total ( LvalueRef::bind(& ( * (temporary!(__tmp_12 =   mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_13 = hm_int__int_::iter ( LvalueRef::bind(&raw const t . __base ) , ) ) ) ) ) , )   ) ) ) ) , )   , )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const deref_1);
    std::cell::LazyCell::force(&*&raw const invoke_3);
    std::cell::LazyCell::force(&*&raw const len_5);
}
