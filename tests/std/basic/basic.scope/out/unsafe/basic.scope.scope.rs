#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut level_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 11 });
pub unsafe fn test_2() {
    let mut level: i32 = 22;
    assert!((level) == (22));
    {
        assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut level_1)) == (11));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut level_1)) = 33;
    }
    assert!((level) == (22));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut level_1)) == (33));
}
pub static mut function_calls_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_4() {
    let mut measure: i32 = 5;
    {
        assert!((measure_5()) == (7));
        assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut function_calls_3)) == (1));
    }
    assert!((measure) == (5));
}
pub unsafe fn measure_5() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut function_calls_3)).prefix_inc();
    return 7;
}
pub type p2_11_unscoped_enumerator_in_both_scopes_Direction = u32;
pub const p2_11_unscoped_enumerator_in_both_scopes_Direction_north:
    p2_11_unscoped_enumerator_in_both_scopes_Direction = 4;
pub const p2_11_unscoped_enumerator_in_both_scopes_Direction_south:
    p2_11_unscoped_enumerator_in_both_scopes_Direction = 9;
pub type p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size = u32;
pub const p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_small:
    p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size = 3;
pub const p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_large:
    p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size = 8;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum {
    __empty: EmptyObject,
}
impl p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum {
    pub unsafe fn scale(this: LvalueRef<Const<Self>>, mut count: i32) -> i32 {
        let this = this.as_ptr() as *const p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum;
        return (count)
            * (p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_large as i32);
    }
}
pub unsafe fn test_6() {
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_north as i32) == (4));
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_north as i32) == (4));
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_south as i32) == (9));
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_south as i32) == (9));
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_small as i32) == (3));
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_small as i32) == (3));
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_large as i32) == (8));
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_large as i32) == (8));
    let mut object: p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum =
        <p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum>::default();
    assert!(
        (p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum::scale(
            LvalueRef::bind(&raw const object),
            2,
        )) == (16)
    );
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_small as i32) == (3));
}
pub static mut count_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_12_class_name_in_own_scope_HasStaticCounter {
    __empty: EmptyObject,
}
impl p2_12_class_name_in_own_scope_HasStaticCounter {
    pub unsafe fn bump() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut count_7)).prefix_inc();
    }
}
pub unsafe fn test_8() {
    p2_12_class_name_in_own_scope_HasStaticCounter::bump();
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut count_7)) == (1));
    p2_12_class_name_in_own_scope_HasStaticCounter::bump();
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut count_7)) == (2));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut count_7)) = 6;
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut count_7)) == (6));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_9 {
    pub namespace_count: i32,
    pub namespace_ratio: f64,
}
pub static mut anon_9: std::cell::LazyCell<anon_9> =
    std::cell::LazyCell::new(|| unsafe { <anon_9>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_10 {
    pub member_count: i32,
    pub member_ratio: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion {
    pub tag: i32,
    pub anon_10: anon_10,
}
impl p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion {
    pub unsafe fn read_count(this: LvalueRef<Const<Self>>) -> i32 {
        let this =
            this.as_ptr() as *const p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion;
        return (*this).anon_10.member_count;
    }
}
pub unsafe fn test_11() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut anon_9)).namespace_count = 4;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut anon_9)).namespace_count) == (4));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut anon_9)).namespace_ratio = 0.25_f64;
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut anon_9)).namespace_ratio) == (0.25_f64)
    );
    let mut object: p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion =
        <p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion>::default();
    object.tag = 1;
    object.anon_10.member_count = 6;
    assert!((object.anon_10.member_count) == (6));
    assert!(
        (p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion::read_count(
            LvalueRef::bind(&raw const object),
        )) == (6)
    );
    object.anon_10.member_ratio = 0.5_f64;
    assert!((object.anon_10.member_ratio) == (0.5_f64));
    assert!((object.tag) == (1));
    let mut anon_12: anon_12 = <anon_12>::default();
    anon_12.block_count = 9;
    assert!((anon_12.block_count) == (9));
    anon_12.block_ratio = 0.75_f64;
    assert!((anon_12.block_ratio) == (0.75_f64));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_12 {
    pub block_count: i32,
    pub block_ratio: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p3_2_const_qualified_member_is_distinct_HasConstOverload {
    pub plain_calls: i32,
    pub const_calls: i32,
}
impl p3_2_const_qualified_member_is_distinct_HasConstOverload {
    pub unsafe fn get_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut p3_2_const_qualified_member_is_distinct_HasConstOverload;
        (*this).plain_calls.prefix_inc();
        return 1;
    }
    pub unsafe fn get_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const p3_2_const_qualified_member_is_distinct_HasConstOverload;
        (*(&raw const (*this).const_calls).cast_mut()).prefix_inc();
        return 2;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p3_2_const_qualified_member_is_distinct_HasConstOverload {
    fn default() -> Self {
        unsafe {
            p3_2_const_qualified_member_is_distinct_HasConstOverload {
                plain_calls: 0,
                const_calls: 0,
            }
        }
    }
}
pub unsafe fn test_13() {
    let mut object: p3_2_const_qualified_member_is_distinct_HasConstOverload =
        <p3_2_const_qualified_member_is_distinct_HasConstOverload>::default();
    let view: *const p3_2_const_qualified_member_is_distinct_HasConstOverload = &object;
    assert!(
        (p3_2_const_qualified_member_is_distinct_HasConstOverload::get_1(LvalueRef::bind(
            &raw mut object
        ),)) == (1)
    );
    assert!((object.plain_calls) == (1));
    assert!((object.const_calls) == (0));
    assert!(
        (p3_2_const_qualified_member_is_distinct_HasConstOverload::get_2(LvalueRef::bind(
            &raw const (*view)
        ),)) == (2)
    );
    assert!((object.plain_calls) == (1));
    assert!((object.const_calls) == (1));
}
pub static mut explicit_calls_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut rvalue_calls_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
    pub base: i32,
}
impl p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
    pub unsafe fn pick_1(
        self_: LvalueRef<
            p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload,
        >,
        mut amount: i32,
    ) -> i32 {
        let self_ = self_.as_ptr()
            as *mut p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut explicit_calls_14)).prefix_inc();
        return ((*self_).base) + (amount);
    }
    pub unsafe fn pick_2(this: RvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_ptr()
            as *mut p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_15)).prefix_inc();
        return (((*this).base) + (amount)) + (100);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
    fn default() -> Self {
        unsafe {
            p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
                base: 10,
            }
        }
    }
}
pub unsafe fn test_16() {
    let mut object: p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload =
        <p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload>::default();
    assert!(
        (p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload::pick_1(
            LvalueRef::bind(&mut object),
            1,
        )) == (11)
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut explicit_calls_14)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_15)) == (0));
    {
        temporary!(__tmp_0: p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload = ZeroInitialization::zero_init());
        assert!(   ( p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload::pick_2 ( RvalueRef::bind(&mut ( * (temporary!(__tmp_0 = <p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload >::default() ) ) ) ) , 2 , ) ) == ( 112 )    )
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut explicit_calls_14)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_15)) == (1));
}
pub static mut lvalue_calls_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut rvalue_calls_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads {
    __empty: EmptyObject,
}
impl p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads {
    pub unsafe fn get_1(this: LvalueRef<Self>) -> i32 {
        let this =
            this.as_ptr() as *mut p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_17)).prefix_inc();
        return 3;
    }
    pub unsafe fn get_2(this: RvalueRef<Self>) -> i32 {
        let this =
            this.as_ptr() as *mut p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_18)).prefix_inc();
        return 4;
    }
}
pub unsafe fn test_19() {
    let mut object: p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads =
        <p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads>::default();
    assert!(
        (p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads::get_1(LvalueRef::bind(
            &raw mut object
        ),)) == (3)
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_17)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_18)) == (0));
    {
        temporary!(__tmp_1: p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads = ZeroInitialization::zero_init());
        assert!(   ( p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads::get_2 ( RvalueRef::bind(&mut ( * (temporary!(__tmp_1 = <p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads >::default() ) ) ) ) , ) ) == ( 4 )    )
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_17)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_18)) == (1));
    assert!(
        (p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads::get_2(RvalueRef::bind(
            &raw mut object
        ),)) == (4)
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_17)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_18)) == (2));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
    pub plain_calls: i32,
    pub const_calls: i32,
}
impl p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn get_1_int(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_ptr()
            as *mut p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload;
        (*this).plain_calls.prefix_inc();
        return (value) + (1);
    }
    pub unsafe fn get_2_int(this: LvalueRef<Const<Self>>, mut value: i32) -> i32 {
        let this = this.as_ptr()
            as *const p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload;
        (*(&raw const (*this).const_calls).cast_mut()).prefix_inc();
        return (value) + (2);
    }
}
impl Default for p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
    fn default() -> Self {
        unsafe {
            p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
                plain_calls: 0,
                const_calls: 0,
            }
        }
    }
}
pub unsafe fn test_20() {
    let mut object: p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload =
        <p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload>::default();
    let view: *const p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload =
        &object;
    assert!(
        (p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload::get_1_int(
            LvalueRef::bind(&raw mut object),
            10,
        )) == (11)
    );
    assert!((object.plain_calls) == (1));
    assert!((object.const_calls) == (0));
    assert!(
        (p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload::get_2_int(
            LvalueRef::bind(&raw const (*view)),
            10,
        )) == (12)
    );
    assert!((object.plain_calls) == (1));
    assert!((object.const_calls) == (1));
}
pub static mut lvalue_calls_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut rvalue_calls_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads {
    __empty: EmptyObject,
}
impl p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads {
    pub unsafe fn get_1_int(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this =  this.as_ptr() as *mut p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads  ;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_21)).prefix_inc();
        return (value) + (3);
    }
    pub unsafe fn get_2_int(this: RvalueRef<Self>, mut value: i32) -> i32 {
        let this =  this.as_ptr() as *mut p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads  ;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_22)).prefix_inc();
        return (value) + (4);
    }
}
pub unsafe fn test_23() {
    let mut object : p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads = <p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads >::default() ;
    assert!(   ( p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads::get_1_int ( LvalueRef::bind(&raw mut object ) , 10 , ) ) == ( 13 )    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_21)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_22)) == (0));
    {
        temporary!(__tmp_2: p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads = ZeroInitialization::zero_init());
        assert!(   ( p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads::get_2_int ( RvalueRef::bind(&mut ( * (temporary!(__tmp_2 = <p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads >::default() ) ) ) ) , 10 , ) ) == ( 14 )    )
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_21)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_22)) == (1));
    assert!(   ( p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads::get_2_int ( RvalueRef::bind(&raw mut object ) , 10 , ) ) == ( 14 )    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut lvalue_calls_21)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut rvalue_calls_22)) == (2));
}
pub static mut friend_calls_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_friend_definition_defines_earlier_friend_declaration_DeclaresFriend {
    __empty: EmptyObject,
}
pub unsafe fn shared_friend_25() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut friend_calls_24)).prefix_inc();
    return 7;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_friend_definition_defines_earlier_friend_declaration_DefinesFriend {
    __empty: EmptyObject,
}
pub unsafe fn test_26() {
    assert!((shared_friend_25()) == (7));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut friend_calls_24)) == (1));
}
pub static mut library_calls_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut local_calls_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn describe_29(mut amount: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut library_calls_27)).prefix_inc();
    return (amount) + (10);
}
pub unsafe fn describe_30(mut amount: f64) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut local_calls_28)).prefix_inc();
    return (amount as i32) + (20);
}
pub unsafe fn test_31() {
    assert!((describe_29(1,)) == (11));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut library_calls_27)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut local_calls_28)) == (0));
    assert!((describe_30(2_f64,)) == (22));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut library_calls_27)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut local_calls_28)) == (1));
}
pub static mut function_calls_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_2_class_and_function_share_name_Reading {
    pub value: i32,
}
pub unsafe fn Reading_33(mut raw_: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut function_calls_32)).prefix_inc();
    return (raw_) + (1);
}
pub unsafe fn test_34() {
    let mut reading: p4_2_class_and_function_share_name_Reading =
        p4_2_class_and_function_share_name_Reading { value: 4 };
    assert!((reading.value) == (4));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut function_calls_32)) == (0));
    assert!((Reading_33(reading.value,)) == (5));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut function_calls_32)) == (1));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_2_class_and_variable_share_name_Limit {
    pub value: i32,
}
pub static mut Limit_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 12 });
pub unsafe fn test_36() {
    let mut limit: p4_2_class_and_variable_share_name_Limit =
        p4_2_class_and_variable_share_name_Limit { value: 3 };
    assert!((limit.value) == (3));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut Limit_35)) == (12));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Limit_35)) += limit.value;
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut Limit_35)) == (15));
    assert!((limit.value) == (3));
}
pub static mut int_calls_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut unit_calls_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub type p4_3_1_typedef_parameter_redeclares_function_Unit = i32;
pub const p4_3_1_typedef_parameter_redeclares_function_Unit_single:
    p4_3_1_typedef_parameter_redeclares_function_Unit = 1;
pub unsafe fn describe_39(mut unit: p4_3_1_typedef_parameter_redeclares_function_Unit) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut unit_calls_38)).prefix_inc();
    return (unit as i32) + (20);
}
pub unsafe fn test_40() {
    assert!((describe_41(3,)) == (13));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut int_calls_37)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut unit_calls_38)) == (0));
    assert!((describe_39(p4_3_1_typedef_parameter_redeclares_function_Unit_single,)) == (21));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut int_calls_37)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut unit_calls_38)) == (1));
}
pub unsafe fn describe_41(mut amount: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut int_calls_37)).prefix_inc();
    return (amount) + (10);
}
pub static mut value_calls_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut pointer_calls_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn describe_44(mut renamed: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_calls_42)).prefix_inc();
    return (renamed) + (10);
}
pub unsafe fn describe_45(mut pointer: *mut i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut pointer_calls_43)).prefix_inc();
    return (*pointer) + (20);
}
pub unsafe fn test_46() {
    let mut amount: i32 = 3;
    assert!((describe_44(amount,)) == (13));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut value_calls_42)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut pointer_calls_43)) == (0));
    assert!((describe_45(&mut amount as *mut i32,)) == (23));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut value_calls_42)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut pointer_calls_43)) == (1));
}
pub static mut value_calls_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut pointer_calls_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn describe_49(mut value: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_calls_47)).prefix_inc();
    return (value) + (10);
}
pub unsafe fn describe_50(mut pointer: *mut i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut pointer_calls_48)).prefix_inc();
    return (*pointer) + (20);
}
pub unsafe fn test_51() {
    let mut amount: i32 = 3;
    assert!((describe_49(amount,)) == (13));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut value_calls_47)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut pointer_calls_48)) == (0));
    assert!((describe_50(&mut amount as *mut i32,)) == (23));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut value_calls_47)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut pointer_calls_48)) == (1));
}
pub static mut type_parameter_calls_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut value_parameter_calls_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn describe_54(mut value: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut type_parameter_calls_52)).prefix_inc();
    return (value) + (10);
}
pub unsafe fn describe_55() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_parameter_calls_53)).prefix_inc();
    return (3) + (20);
}
pub unsafe fn test_56() {
    assert!((describe_54(3,)) == (13));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut type_parameter_calls_52)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut value_parameter_calls_53)) == (0));
    assert!((describe_55()) == (23));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut type_parameter_calls_52)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut value_parameter_calls_53)) == (1));
}
pub static mut version_calls_57: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn version_59() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut version_calls_57)).prefix_inc();
    return 2;
}
pub static mut revision_58: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 40 });
pub unsafe fn test_60() {
    assert!((version_59()) == (2));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut version_calls_57)) == (1));
    assert!((version_59()) == (2));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut version_calls_57)) == (2));
    assert!(
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut revision_58)) as *mut i32)
            == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut revision_58)) as *mut i32)
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut revision_58)) = 41;
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut revision_58)) == (41));
}
pub unsafe fn next_id_61() -> i32 {
    return *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_62)).prefix_inc();
}
pub unsafe fn next_id_63() -> i32 {
    return *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_64)).prefix_inc();
}
pub unsafe fn test_65() {
    assert!((next_id_61()) == (1));
    assert!((next_id_61()) == (2));
    assert!((next_id_63()) == (1));
    assert!((next_id_61()) == (3));
    assert!((next_id_63()) == (2));
}
static mut last_62: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut last_64: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_4();
    test_6();
    test_8();
    test_11();
    test_13();
    test_16();
    test_19();
    test_20();
    test_23();
    test_26();
    test_31();
    test_34();
    test_36();
    test_40();
    test_46();
    test_51();
    test_56();
    test_60();
    test_65();
    return 0;
}
pub static mut disable_sized_range_66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const level_1);
    std::cell::LazyCell::force(&*&raw const function_calls_3);
    std::cell::LazyCell::force(&*&raw const count_7);
    std::cell::LazyCell::force(&*&raw const anon_9);
    std::cell::LazyCell::force(&*&raw const explicit_calls_14);
    std::cell::LazyCell::force(&*&raw const rvalue_calls_15);
    std::cell::LazyCell::force(&*&raw const lvalue_calls_17);
    std::cell::LazyCell::force(&*&raw const rvalue_calls_18);
    std::cell::LazyCell::force(&*&raw const lvalue_calls_21);
    std::cell::LazyCell::force(&*&raw const rvalue_calls_22);
    std::cell::LazyCell::force(&*&raw const friend_calls_24);
    std::cell::LazyCell::force(&*&raw const library_calls_27);
    std::cell::LazyCell::force(&*&raw const local_calls_28);
    std::cell::LazyCell::force(&*&raw const function_calls_32);
    std::cell::LazyCell::force(&*&raw const Limit_35);
    std::cell::LazyCell::force(&*&raw const int_calls_37);
    std::cell::LazyCell::force(&*&raw const unit_calls_38);
    std::cell::LazyCell::force(&*&raw const value_calls_42);
    std::cell::LazyCell::force(&*&raw const pointer_calls_43);
    std::cell::LazyCell::force(&*&raw const value_calls_47);
    std::cell::LazyCell::force(&*&raw const pointer_calls_48);
    std::cell::LazyCell::force(&*&raw const type_parameter_calls_52);
    std::cell::LazyCell::force(&*&raw const value_parameter_calls_53);
    std::cell::LazyCell::force(&*&raw const version_calls_57);
    std::cell::LazyCell::force(&*&raw const revision_58);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_66);
}
