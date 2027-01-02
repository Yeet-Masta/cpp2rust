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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_2_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_1_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_1_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_0_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_16_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_15_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_15_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_14_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_14_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_13_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_13_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_12_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_12_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_11_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_11_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_10_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_10_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_9_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_9_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_8_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_8_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_7_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_7_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_6_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_6_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_5_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_5_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_4_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_4_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_3_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct prio_3_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: prio_2_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct anon_0 {}
impl anon_0 {
    pub fn operator_call_1_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<hm_int__int__item>>,
    ) -> LvalueRef<Const<hm_int__int__item>> {
        let this = this.const_cast();
        let v = v.const_cast();
        return LvalueRef::bind((v).clone());
    }
    pub fn operator_call_1_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        v: RvalueRef<pr_int__int_>,
    ) -> RvalueRef<pr_int__int_> {
        let this = this.const_cast();
        let v = v.as_pointer();
        return RvalueRef::bind((v).clone());
    }
    pub fn operator_call_1_struct_pr_int__int__ref(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<pr_int__int_>,
    ) -> LvalueRef<pr_int__int_> {
        let this = this.const_cast();
        let v = v.as_pointer();
        return LvalueRef::bind((v).clone());
    }
    pub fn operator_call_2_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        mut v: Ptr<pr_int__int_>,
    ) -> LvalueRef<pr_int__int_> {
        let this = this.const_cast();
        return LvalueRef::bind(v);
    }
    pub fn operator_call_2_int__int__int_(
        this: LvalueRef<Const<Self>>,
        mut v: FnPtr<fn(i32, i32) -> i32>,
    ) -> FnPtr<fn(i32, i32) -> i32> {
        let this = this.const_cast();
        return v;
    }
}
thread_local!(
    pub static deref_1: Value<anon_0> = Rc::new(RefCell::new(<anon_0>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct anon_2 {}
impl anon_2 {
    fn impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<pr_int__int_>>) -> i32>>>,
        mut _a1: prio_2_,
        v: RvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let v = v.as_pointer();
        return {
            let __callee = a.read();
            __callee.call(LvalueRef::bind(
                ({
                    anon_0::operator_call_1_struct_pr_int__int_(
                        LvalueRef::bind(deref_1.with(|v| v.as_pointer())),
                        RvalueRef::bind((v).clone()),
                    )
                })
                .as_pointer(),
            ))
        };
    }
    fn impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<pr_int__int_>>) -> i32>>>,
        mut _a1: prio_2_,
        v: LvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let v = v.as_pointer();
        return {
            let __callee = a.read();
            __callee.call(LvalueRef::bind(
                ({
                    anon_0::operator_call_1_struct_pr_int__int__ref(
                        LvalueRef::bind(deref_1.with(|v| v.as_pointer())),
                        LvalueRef::bind((v).clone()),
                    )
                })
                .as_pointer(),
            ))
        };
    }
    fn impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<pr_int__int_>>) -> i32>>>,
        mut _a1: prio_2_,
        v: RvalueRef<Ptr<pr_int__int_>>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let v = v.as_pointer();
        return {
            let __callee = a.read();
            __callee.call(LvalueRef::bind(
                ({
                    anon_0::operator_call_2_struct_pr_int__int_(
                        LvalueRef::bind(deref_1.with(|v| v.as_pointer())),
                        v.read(),
                    )
                })
                .as_pointer(),
            ))
        };
    }
    fn impl_1_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
                >,
            >,
        >,
        mut _a1: prio_2_,
        v: LvalueRef<Const<hm_int__int__item>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let a = a.const_cast();
        let v = v.const_cast();
        return LvalueRef::bind(
            ({
                let __callee = a.read();
                __callee.call(LvalueRef::bind(
                    ({
                        anon_0::operator_call_1_const_struct_hm_int__int__item_ref(
                            LvalueRef::bind(deref_1.with(|v| v.as_pointer())),
                            LvalueRef::bind((v).clone()),
                        )
                    })
                    .const_cast(),
                ))
            })
            .const_cast(),
        );
    }
    fn impl_1_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
                >,
            >,
        >,
        mut _a1: prio_2_,
        v: LvalueRef<Const<hm_int__int__item>>,
    ) -> pr_int__int_ {
        let this = this.const_cast();
        let a = a.const_cast();
        let v = v.const_cast();
        return {
            let __callee = a.read();
            __callee.call(LvalueRef::bind(
                ({
                    anon_0::operator_call_1_const_struct_hm_int__int__item_ref(
                        LvalueRef::bind(deref_1.with(|v| v.as_pointer())),
                        LvalueRef::bind((v).clone()),
                    )
                })
                .const_cast(),
            ))
        };
    }
    fn impl_2_int_pr_int__int__ptr_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<DataMemberPointer>,
        mut _a1: prio_1_,
        v: RvalueRef<pr_int__int_>,
    ) -> RvalueRef<i32> {
        let this = this.const_cast();
        let a = a.as_pointer();
        let v = v.as_pointer();
        return RvalueRef::bind(
            (({
                anon_0::operator_call_1_struct_pr_int__int_(
                    LvalueRef::bind(deref_1.with(|v| v.as_pointer())),
                    RvalueRef::bind((v).clone()),
                )
            })
            .as_pointer())
            .member::<i32>(a.read()),
        );
    }
    fn impl_3_int__ref__int__int__int_int(
        this: LvalueRef<Const<Self>>,
        a: FnPtr<fn(i32, i32) -> i32>,
        mut _a1: prio_0_,
        ds_2: RvalueRef<i32>,
        ds_3: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let ds_2 = ds_2.as_pointer();
        let ds_3 = ds_3.as_pointer();
        return {
            ({
                anon_0::operator_call_2_int__int__int_(
                    LvalueRef::bind(deref_1.with(|v| v.as_pointer())),
                    (a).clone(),
                )
            })
            .call(ds_2.read(), ds_3.read())
        };
    }
    pub fn operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<pr_int__int_>>) -> i32>>>,
        ds: RvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let ds = ds.as_pointer();
        return {
            anon_2::impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int_(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((a).clone()),
                {
                    <prio_16_>::default()
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                },
                RvalueRef::bind((ds).clone()),
            )
        };
    }
    pub fn operator_call_4_int_pr_int__int__ptr_struct_pr_int__int_(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<DataMemberPointer>,
        ds: RvalueRef<pr_int__int_>,
    ) -> RvalueRef<i32> {
        let this = this.const_cast();
        let a = a.as_pointer();
        let ds = ds.as_pointer();
        return RvalueRef::bind(
            ({
                anon_2::impl_2_int_pr_int__int__ptr_struct_pr_int__int_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((a).clone()),
                    {
                        <prio_16_>::default()
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                            .__base
                    },
                    RvalueRef::bind((ds).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<pr_int__int_>>) -> i32>>>,
        ds: LvalueRef<pr_int__int_>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let ds = ds.as_pointer();
        return {
            anon_2::impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((a).clone()),
                {
                    <prio_16_>::default()
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                },
                LvalueRef::bind((ds).clone()),
            )
        };
    }
    pub fn operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<pr_int__int_>>) -> i32>>>,
        ds: RvalueRef<Ptr<pr_int__int_>>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let ds = ds.as_pointer();
        return {
            anon_2::impl_1_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((a).clone()),
                {
                    <prio_16_>::default()
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                },
                RvalueRef::bind((ds).clone()),
            )
        };
    }
    pub fn operator_call_4_int__ref__int__int__int_int(
        this: LvalueRef<Const<Self>>,
        a: FnPtr<fn(i32, i32) -> i32>,
        ds_1: RvalueRef<i32>,
        ds_2: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let ds_1 = ds_1.as_pointer();
        let ds_2 = ds_2.as_pointer();
        return {
            anon_2::impl_3_int__ref__int__int__int_int(
                LvalueRef::bind(this.clone()),
                (a).clone(),
                {
                    <prio_16_>::default()
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                },
                RvalueRef::bind((ds_1).clone()),
                RvalueRef::bind((ds_2).clone()),
            )
        };
    }
    pub fn operator_call_4_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
                >,
            >,
        >,
        ds: LvalueRef<Const<hm_int__int__item>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let a = a.const_cast();
        let ds = ds.const_cast();
        return LvalueRef ::bind (   (  { anon_2::impl_1_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (a ).clone() ) , { <prio_16_ >::default() . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base  } , LvalueRef ::bind ( (ds ).clone() ) , ) }   ).const_cast()   ) ;
    }
    pub fn operator_call_4_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                MemberFunctionPointer<
                    FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
                >,
            >,
        >,
        ds: LvalueRef<Const<hm_int__int__item>>,
    ) -> pr_int__int_ {
        let this = this.const_cast();
        let a = a.const_cast();
        let ds = ds.const_cast();
        return {
            anon_2::impl_1_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (a ).clone() ) , { <prio_16_ >::default() . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base . __base  } , LvalueRef ::bind ( (ds ).clone() ) , )
        };
    }
}
thread_local!(
    pub static invoke_3: Value<anon_2> = Rc::new(RefCell::new(<anon_2>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct anon_4 {}
impl anon_4 {
    pub fn impl_1_struct_hm_int__int_(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<hm_int__int_>>,
        mut _a1: prio_1_,
    ) -> i32 {
        let this = this.const_cast();
        let v = v.const_cast();
        return { hm_int__int_::len(LvalueRef::bind((v).clone())) };
    }
    pub fn impl_2_int(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<i32>>,
        mut _a1: prio_0_,
    ) -> i32 {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return -1_i32;
    }
    pub fn operator_call_3_struct_hm_int__int_(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<hm_int__int_>>,
    ) -> i32 {
        let this = this.const_cast();
        let v = v.const_cast();
        return {
            anon_4::impl_1_struct_hm_int__int_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((v).clone()),
                {
                    <prio_16_>::default()
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                },
            )
        };
    }
    pub fn operator_call_3_int(this: LvalueRef<Const<Self>>, v: LvalueRef<Const<i32>>) -> i32 {
        let this = this.const_cast();
        let v = v.const_cast();
        return {
            anon_4::impl_2_int(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((v).clone()),
                {
                    <prio_16_>::default()
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                        .__base
                },
            )
        };
    }
}
thread_local!(
    pub static len_5: Value<anon_4> = Rc::new(RefCell::new(<anon_4>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct pr_int__int_ {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl pr_int__int_ {
    pub fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, first).read() + field!(this, second).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ {
    #[offset(0)]
    #[byte_size(8)]
    pub it: Ptr<hm_int__int__item>,
    #[offset(8)]
    #[byte_size(16)]
    pub f: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>>,
}
impl mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        it: LvalueRef<Const<Ptr<hm_int__int__item>>>,
        mut f: MemberFunctionPointer<
            FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> pr_int__int_>,
        >,
    ) {
        let it = it.const_cast();
        field!(this, it).write(it.read());
        field!(this, f).write((f).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> pr_int__int_ {
        let this = this.const_cast();
        return {
            anon_2 :: operator_call_4_struct_pr_int__int___hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(invoke_3.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , f) ) , LvalueRef ::bind ( field!(this , it).cloned() ) , )
        };
    }
    pub fn operator_inc(
        this: LvalueRef<Self>,
    ) -> LvalueRef<mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_>
    {
        let this = this.as_pointer();
        field!(this, it).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ {
    #[offset(0)]
    #[byte_size(8)]
    pub it: Ptr<hm_int__int__item>,
    #[offset(8)]
    #[byte_size(16)]
    pub f: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
    >,
}
impl mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        it: LvalueRef<Const<Ptr<hm_int__int__item>>>,
        mut f: MemberFunctionPointer<
            FnPtr<fn(LvalueRef<Const<hm_int__int__item>>) -> LvalueRef<Const<i32>>>,
        >,
    ) {
        let it = it.const_cast();
        field!(this, it).write(it.read());
        field!(this, f).write((f).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( (  { anon_2 :: operator_call_4_const_int_ref_hm_int__int__item_ptrconst_ref__void__const_const_struct_hm_int__int__item_ref ( LvalueRef::bind(invoke_3.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , f) ) , LvalueRef ::bind ( field!(this , it).cloned() ) , ) }   ).const_cast() ) ;
    }
    pub fn operator_inc(
        this: LvalueRef<Self>,
    ) -> LvalueRef<mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_>
    {
        let this = this.as_pointer();
        field!(this, it).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl hm_int__int_ {
    pub fn constructor_2_1(this: Ptr<Self>, o: LvalueRef<Const<hm_int__int_>>, mut c: i32) {
        let o = o.const_cast();
        field!(this, items).write(
            (0..4)
                .map(|_| <hm_int__int__item>::default())
                .collect::<Box<[hm_int__int__item]>>(),
        );
        field!(this, n).write(0);
        let it: Value<
            mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_,
        > = Rc::new(RefCell::new({
            hm_int__int_::iter(LvalueRef::bind((o).clone()))
        }));
        {
            let mut i: i32 = 0;
            'loop_: while i < c {
                'for_body: {
                    let mut p: pr_int__int_ = {
                        mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , )
                    };
                    {
                        hm_int__int_::add(LvalueRef::bind(this.clone()), p.first, p.second)
                    };
                }
                {
                    i.postfix_inc();
                    mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ :: operator_inc ( LvalueRef::bind(it .as_pointer() ) , )
                };
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct hm_int__int__item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: i32,
}
impl hm_int__int__item {
    pub fn get(this: LvalueRef<Const<Self>>) -> pr_int__int_ {
        let this = this.const_cast();
        return pr_int__int_ {
            first: field!(this, key).read(),
            second: field!(this, value).read(),
        };
    }
    pub fn k(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, key));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(36)]
pub struct hm_int__int_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(4)]
    pub items: Box<[hm_int__int__item]>,
    #[offset(32)]
    pub n: i32,
}
impl hm_int__int_ {
    pub fn add(this: LvalueRef<Self>, mut k: i32, mut v: i32) {
        let this = this.as_pointer();
        let __rhs = hm_int__int__item { key: k, value: v };
        array_elem!(
            this,
            items,
            field!(this, n).with_mut(|__v| __v.postfix_inc())
        )
        .write(__rhs);
    }
    pub fn iter(
        this: LvalueRef<Const<Self>>,
    ) -> mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ {
        let this = this.const_cast();
        return {
            temporary!(__tmp_0: Value<Ptr< hm_int__int__item > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_::constructor_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(array_field_ptr!(this , items) ))) ), MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<Const<hm_int__int__item >>,) -> pr_int__int_ >::new(hm_int__int__item::get) ) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn keys(
        this: LvalueRef<Const<Self>>,
    ) -> mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ {
        let this = this.const_cast();
        return {
            temporary!(__tmp_1: Value<Ptr< hm_int__int__item > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_::constructor_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(array_field_ptr!(this , items) ))) ), MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<Const<hm_int__int__item >>,) -> LvalueRef<Const<i32 >>>::new(hm_int__int__item::k) ) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn len(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, n).read();
    }
}
impl Default for hm_int__int_ {
    fn default() -> Self {
        {
            hm_int__int_ {
                items: (0..4)
                    .map(|_| <hm_int__int__item>::default())
                    .collect::<Box<[hm_int__int__item]>>(),
                n: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(36)]
pub struct Sub {
    #[offset(0)]
    #[byte_size(36)]
    pub __base: hm_int__int_,
}
impl Sub {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Sub>>) {
        let o = o.const_cast();
        hm_int__int_::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(o, __base)),
            { (*o.upgrade().deref()).__base.n },
        );
    }
}
impl Default for Sub {
    fn default() -> Self {
        {
            Sub {
                __base: <hm_int__int_>::default(),
            }
        }
    }
}
pub fn plain_6(mut a: i32, mut b: i32) -> i32 {
    return (a * 10) + b;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let m: Value<hm_int__int_> = Rc::new(RefCell::new(<hm_int__int_>::default()));
    {
        hm_int__int_::add(LvalueRef::bind(m.as_pointer()), 1, 2)
    };
    {
        hm_int__int_::add(LvalueRef::bind(m.as_pointer()), 3, 4)
    };
    object!(
        c,
        hm_int__int_::constructor_2_1(LvalueRef::bind(m.as_pointer()), 2)
    );
    printf!(
        b"%d %d %d\n",
        { (*c.borrow()).n },
        field!(array_elem!(c.as_pointer(), items, 1), key).read(),
        field!(array_elem!(c.as_pointer(), items, 1), value).read()
    );
    let k: Value<mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_> =
        Rc::new(RefCell::new({
            hm_int__int_::keys(LvalueRef::bind(c.as_pointer()))
        }));
    mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_::operator_inc(
        LvalueRef::bind(k.as_pointer()),
    );
    printf!( b"%d\n" ,  (  { mapit_const_hm_int__int__item_ptr__const_int_ref_hm_int__int__item_ptr____const_ :: operator_deref ( LvalueRef::bind(k .as_pointer() ) , ) }   ).const_cast().read()  );
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                anon_4::operator_call_3_struct_hm_int__int_(
                    LvalueRef::bind(len_5.with(|v| v.as_pointer())),
                    LvalueRef::bind(c.as_pointer()),
                )
            },
            {
                temporary!(__tmp_2 = Rc::new(RefCell::new(5)));
                anon_4::operator_call_3_int(
                    LvalueRef::bind(len_5.with(|v| v.as_pointer())),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            }
        )
    };
    {
        temporary!(__tmp_3: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<pr_int__int_ >>,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<pr_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<pr_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                        fn(LvalueRef<Const<pr_int__int_>>) -> i32,
                    >::new(
                        pr_int__int_::total
                    ))))
                );
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(pr_int__int_ {
                        first: 5,
                        second: 6,
                    }))
                );
                anon_2::operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int_(
                    LvalueRef::bind(invoke_3.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_3.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            },
            ({
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                        offset_of_field!(pr_int__int_, second) as isize
                    )))
                );
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new(pr_int__int_ {
                        first: 5,
                        second: 6,
                    }))
                );
                anon_2::operator_call_4_int_pr_int__int__ptr_struct_pr_int__int_(
                    LvalueRef::bind(invoke_3.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
            .as_pointer()
            .read()
        )
    };
    let q: Value<pr_int__int_> = Rc::new(RefCell::new(pr_int__int_ {
        first: 7,
        second: 8,
    }));
    {
        temporary!(__tmp_7: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<pr_int__int_ >>,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<pr_int__int_ >>,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< pr_int__int_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                        fn(LvalueRef<Const<pr_int__int_>>) -> i32,
                    >::new(
                        pr_int__int_::total
                    ))))
                );
                anon_2::operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ref(
                    LvalueRef::bind(invoke_3.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_7.as_pointer()),
                    LvalueRef::bind(q.as_pointer()),
                )
            },
            {
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                        fn(LvalueRef<Const<pr_int__int_>>) -> i32,
                    >::new(
                        pr_int__int_::total
                    ))))
                );
                temporary!(__tmp_9 = Rc::new(RefCell::new(q.as_pointer())));
                anon_2::operator_call_4_int__pr_int__int__ptr__void__const_struct_pr_int__int__ptr(
                    LvalueRef::bind(invoke_3.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_8.as_pointer()),
                    RvalueRef::bind(__tmp_9.as_pointer()),
                )
            },
            {
                temporary!(__tmp_10 = Rc::new(RefCell::new(4)));
                temporary!(__tmp_11 = Rc::new(RefCell::new(2)));
                anon_2::operator_call_4_int__ref__int__int__int_int(
                    LvalueRef::bind(invoke_3.with(|v| v.as_pointer())),
                    FnPtr::<fn(i32, i32) -> i32>::new(plain_6),
                    RvalueRef::bind(__tmp_10.as_pointer()),
                    RvalueRef::bind(__tmp_11.as_pointer()),
                )
            }
        )
    };
    let s: Value<Sub> = Rc::new(RefCell::new(<Sub>::default()));
    {
        hm_int__int_::add(LvalueRef::bind(field_ptr!(s.as_pointer(), __base)), 8, 9)
    };
    object!(t, Sub::constructor_2(LvalueRef::bind(s.as_pointer())));
    printf!(
        b"%d %d\n",
        { (*t.borrow()).__base.n },
        field!(
            array_elem!(field_ptr!(t.as_pointer(), __base), items, 0),
            value
        )
        .read()
    );
    {
        temporary!(__tmp_13: Value<mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<pr_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            pr_int__int_::total(LvalueRef::bind(temporary!(
                __tmp_12 = Rc::new(RefCell::new({
                    mapit_const_hm_int__int__item_ptr__pr_int__int___hm_int__int__item_ptr____const_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { hm_int__int_::iter ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) }   )))) , )
                }))
            )))
        })
    };
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = deref_1.with(|_| ());
    let _ = invoke_3.with(|_| ());
    let _ = len_5.with(|_| ());
}
