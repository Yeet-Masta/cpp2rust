extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static level_1: Value<i32> = Rc::new(RefCell::new(11));
);
pub fn test_2() {
    let mut level: i32 = 22;
    assert!(level == 22);
    {
        assert!(level_1.with(|rc| *rc.borrow()) == 11);
        level_1.with(|rc| *rc.borrow_mut() = 33);
    }
    assert!(level == 22);
    assert!(level_1.with(|rc| *rc.borrow()) == 33);
}
thread_local!(
    pub static function_calls_3: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn test_4() {
    let mut measure: i32 = 5;
    {
        assert!(({ measure_5() }) == 7);
        assert!(function_calls_3.with(|rc| *rc.borrow()) == 1);
    }
    assert!(measure == 5);
}
pub fn measure_5() -> i32 {
    (*function_calls_3.with(Value::clone).borrow_mut()).prefix_inc();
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum {}
impl p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum {
    pub fn scale(this: LvalueRef<Const<Self>>, mut count: i32) -> i32 {
        let this = this.const_cast();
        return count
            * (p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_large as i32);
    }
}
pub fn test_6() {
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_north as i32) == 4);
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_north as i32) == 4);
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_south as i32) == 9);
    assert!((p2_11_unscoped_enumerator_in_both_scopes_Direction_south as i32) == 9);
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_small as i32) == 3);
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_small as i32) == 3);
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_large as i32) == 8);
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_large as i32) == 8);
    let object: Value<p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum> = Rc::new(
        RefCell::new(<p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum>::default()),
    );
    assert!(
        ({
            p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum::scale(
                LvalueRef::bind(object.as_pointer()),
                2,
            )
        }) == 16
    );
    assert!((p2_11_unscoped_enumerator_in_both_scopes_HasUnscopedEnum_Size_small as i32) == 3);
}
thread_local!(
    pub static count_7: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p2_12_class_name_in_own_scope_HasStaticCounter {}
impl p2_12_class_name_in_own_scope_HasStaticCounter {
    pub fn bump() {
        (*count_7.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_8() {
    {
        p2_12_class_name_in_own_scope_HasStaticCounter::bump()
    };
    assert!(count_7.with(|rc| *rc.borrow()) == 1);
    {
        p2_12_class_name_in_own_scope_HasStaticCounter::bump()
    };
    assert!(count_7.with(|rc| *rc.borrow()) == 2);
    count_7.with(|rc| *rc.borrow_mut() = 6);
    assert!(count_7.with(|rc| *rc.borrow()) == 6);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_9 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_9 {
    pub fn namespace_count(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn namespace_ratio(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
}
thread_local!(
    pub static anon_9: Value<anon_9> = Rc::new(RefCell::new(<anon_9>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_10 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_10 {
    pub fn member_count(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn member_ratio(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub anon_10: anon_10,
}
impl p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion {
    pub fn read_count(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return anon_10::member_count(field_ptr!(this, anon_10)).read();
    }
}
pub fn test_11() {
    anon_9::namespace_count(anon_9.with(|v| v.as_pointer())).write(4);
    assert!((anon_9::namespace_count(anon_9.with(|v| v.as_pointer())).read()) == 4);
    anon_9::namespace_ratio(anon_9.with(|v| v.as_pointer())).write(0.25_f64);
    assert!((anon_9::namespace_ratio(anon_9.with(|v| v.as_pointer())).read()) == 0.25_f64);
    let object: Value<p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion> = Rc::new(
        RefCell::new(<p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion>::default()),
    );
    (*object.borrow_mut()).tag = 1;
    anon_10::member_count(field_ptr!(object.as_pointer(), anon_10)).write(6);
    assert!((anon_10::member_count(field_ptr!(object.as_pointer(), anon_10)).read()) == 6);
    assert!(
        ({
            p2_13_anonymous_union_members_in_parent_scope_HasAnonymousUnion::read_count(
                LvalueRef::bind(object.as_pointer()),
            )
        }) == 6
    );
    anon_10::member_ratio(field_ptr!(object.as_pointer(), anon_10)).write(0.5_f64);
    assert!((anon_10::member_ratio(field_ptr!(object.as_pointer(), anon_10)).read()) == 0.5_f64);
    assert!({ (*object.borrow()).tag } == 1);
    let anon_12: Value<anon_12> = Rc::new(RefCell::new(<anon_12>::default()));
    anon_12::block_count(anon_12.as_pointer()).write(9);
    assert!((anon_12::block_count(anon_12.as_pointer()).read()) == 9);
    anon_12::block_ratio(anon_12.as_pointer()).write(0.75_f64);
    assert!((anon_12::block_ratio(anon_12.as_pointer()).read()) == 0.75_f64);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_12 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_12 {
    pub fn block_count(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn block_ratio(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p3_2_const_qualified_member_is_distinct_HasConstOverload {
    #[offset(0)]
    pub plain_calls: i32,
    #[offset(4)]
    pub const_calls: i32,
}
impl p3_2_const_qualified_member_is_distinct_HasConstOverload {
    pub fn get_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        field!(this, plain_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return 1;
    }
    pub fn get_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        field!(this, const_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return 2;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p3_2_const_qualified_member_is_distinct_HasConstOverload {
    fn default() -> Self {
        {
            p3_2_const_qualified_member_is_distinct_HasConstOverload {
                plain_calls: 0,
                const_calls: 0,
            }
        }
    }
}
pub fn test_13() {
    let object: Value<p3_2_const_qualified_member_is_distinct_HasConstOverload> = Rc::new(
        RefCell::new(<p3_2_const_qualified_member_is_distinct_HasConstOverload>::default()),
    );
    let view: Ptr<p3_2_const_qualified_member_is_distinct_HasConstOverload> = object.as_pointer();
    assert!(
        ({
            p3_2_const_qualified_member_is_distinct_HasConstOverload::get_1(LvalueRef::bind(
                object.as_pointer(),
            ))
        }) == 1
    );
    assert!({ (*object.borrow()).plain_calls } == 1);
    assert!({ (*object.borrow()).const_calls } == 0);
    assert!(
        ({
            p3_2_const_qualified_member_is_distinct_HasConstOverload::get_2(LvalueRef::bind(
                (view).clone(),
            ))
        }) == 2
    );
    assert!({ (*object.borrow()).plain_calls } == 1);
    assert!({ (*object.borrow()).const_calls } == 1);
}
thread_local!(
    pub static explicit_calls_14: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static rvalue_calls_15: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
    #[offset(0)]
    pub base: i32,
}
impl p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
    pub fn pick_1(
        self_: LvalueRef<
            p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload,
        >,
        mut amount: i32,
    ) -> i32 {
        let self_ = self_.as_pointer();
        (*explicit_calls_14.with(Value::clone).borrow_mut()).prefix_inc();
        return { field!(self_, base).read() } + { amount };
    }
    pub fn pick_2(this: RvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_pointer();
        (*rvalue_calls_15.with(Value::clone).borrow_mut()).prefix_inc();
        return (field!(this, base).read() + amount) + 100;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
    fn default() -> Self {
        {
            p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload {
                base: 10,
            }
        }
    }
}
pub fn test_16() {
    let object: Value<
        p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload,
    > = Rc::new(RefCell::new(
        <p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload>::default(),
    ));
    assert!(
        ({
            p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload::pick_1(
                LvalueRef::bind(object.as_pointer()),
                1,
            )
        }) == 11
    );
    assert!(explicit_calls_14.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_15.with(|rc| *rc.borrow()) == 0);
    {
        temporary!(__tmp_0: Value<p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload::pick_2 ( RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(<p3_2_explicit_object_and_rvalue_members_are_distinct_HasExplicitObjectOverload >::default() )))) , 2 , )
            }) == 112
        )
    };
    assert!(explicit_calls_14.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_15.with(|rc| *rc.borrow()) == 1);
}
thread_local!(
    pub static lvalue_calls_17: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static rvalue_calls_18: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads {}
impl p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads {
    pub fn get_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        (*lvalue_calls_17.with(Value::clone).borrow_mut()).prefix_inc();
        return 3;
    }
    pub fn get_2(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        (*rvalue_calls_18.with(Value::clone).borrow_mut()).prefix_inc();
        return 4;
    }
}
pub fn test_19() {
    let object: Value<p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads> = Rc::new(
        RefCell::new(<p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads>::default()),
    );
    assert!(
        ({
            p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads::get_1(
                LvalueRef::bind(object.as_pointer()),
            )
        }) == 3
    );
    assert!(lvalue_calls_17.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_18.with(|rc| *rc.borrow()) == 0);
    {
        temporary!(__tmp_1: Value<p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads::get_2 ( RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads >::default() )))) , )
            }) == 4
        )
    };
    assert!(lvalue_calls_17.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_18.with(|rc| *rc.borrow()) == 1);
    assert!(
        ({
            p3_2_ref_qualified_members_are_distinct_HasRefQualifiedOverloads::get_2(
                RvalueRef::bind(object.as_pointer()),
            )
        }) == 4
    );
    assert!(lvalue_calls_17.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_18.with(|rc| *rc.borrow()) == 2);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
    #[offset(0)]
    pub plain_calls: i32,
    #[offset(4)]
    pub const_calls: i32,
}
impl p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn get_1_int(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_pointer();
        field!(this, plain_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return value + 1;
    }
    pub fn get_2_int(this: LvalueRef<Const<Self>>, mut value: i32) -> i32 {
        let this = this.const_cast();
        field!(this, const_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return value + 2;
    }
}
impl Default for p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
    fn default() -> Self {
        {
            p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload {
                plain_calls: 0,
                const_calls: 0,
            }
        }
    }
}
pub fn test_20() {
    let object: Value<p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload> =
        Rc::new(RefCell::new(
            <p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload>::default(
            ),
        ));
    let view: Ptr<p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload> =
        object.as_pointer();
    assert!(
        ({
            p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload::get_1_int(
                LvalueRef::bind(object.as_pointer()),
                10,
            )
        }) == 11
    );
    assert!({ (*object.borrow()).plain_calls } == 1);
    assert!({ (*object.borrow()).const_calls } == 0);
    assert!(
        ({
            p3_4_const_qualified_member_templates_are_distinct_HasConstTemplateOverload::get_2_int(
                LvalueRef::bind((view).clone()),
                10,
            )
        }) == 12
    );
    assert!({ (*object.borrow()).plain_calls } == 1);
    assert!({ (*object.borrow()).const_calls } == 1);
}
thread_local!(
    pub static lvalue_calls_21: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static rvalue_calls_22: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads {}
impl p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads {
    pub fn get_1_int(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_pointer();
        (*lvalue_calls_21.with(Value::clone).borrow_mut()).prefix_inc();
        return value + 3;
    }
    pub fn get_2_int(this: RvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_pointer();
        (*rvalue_calls_22.with(Value::clone).borrow_mut()).prefix_inc();
        return value + 4;
    }
}
pub fn test_23() {
    let object : Value<p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads > = Rc::new(RefCell::new(<p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads >::default() )) ;
    assert!(
        ({
            p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads::get_1_int ( LvalueRef::bind(object .as_pointer() ) , 10 , )
        }) == 13
    );
    assert!(lvalue_calls_21.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_22.with(|rc| *rc.borrow()) == 0);
    {
        temporary!(__tmp_2: Value<p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads::get_2_int ( RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(<p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads >::default() )))) , 10 , )
            }) == 14
        )
    };
    assert!(lvalue_calls_21.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_22.with(|rc| *rc.borrow()) == 1);
    assert!(
        ({
            p3_4_ref_qualified_member_templates_are_distinct_HasRefQualifiedTemplateOverloads::get_2_int ( RvalueRef::bind(object .as_pointer() ) , 10 , )
        }) == 14
    );
    assert!(lvalue_calls_21.with(|rc| *rc.borrow()) == 1);
    assert!(rvalue_calls_22.with(|rc| *rc.borrow()) == 2);
}
thread_local!(
    pub static friend_calls_24: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p4_friend_definition_defines_earlier_friend_declaration_DeclaresFriend {}
pub fn shared_friend_25() -> i32 {
    (*friend_calls_24.with(Value::clone).borrow_mut()).prefix_inc();
    return 7;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p4_friend_definition_defines_earlier_friend_declaration_DefinesFriend {}
pub fn test_26() {
    assert!(({ shared_friend_25() }) == 7);
    assert!(friend_calls_24.with(|rc| *rc.borrow()) == 1);
}
thread_local!(
    pub static library_calls_27: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static local_calls_28: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn describe_29(mut amount: i32) -> i32 {
    (*library_calls_27.with(Value::clone).borrow_mut()).prefix_inc();
    return amount + 10;
}
pub fn describe_30(mut amount: f64) -> i32 {
    (*local_calls_28.with(Value::clone).borrow_mut()).prefix_inc();
    return (amount as i32) + 20;
}
pub fn test_31() {
    assert!(({ describe_29(1,) }) == 11);
    assert!(library_calls_27.with(|rc| *rc.borrow()) == 1);
    assert!(local_calls_28.with(|rc| *rc.borrow()) == 0);
    assert!(({ describe_30(2_f64,) }) == 22);
    assert!(library_calls_27.with(|rc| *rc.borrow()) == 1);
    assert!(local_calls_28.with(|rc| *rc.borrow()) == 1);
}
thread_local!(
    pub static function_calls_32: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_2_class_and_function_share_name_Reading {
    #[offset(0)]
    pub value: i32,
}
pub fn Reading_33(mut raw_: i32) -> i32 {
    (*function_calls_32.with(Value::clone).borrow_mut()).prefix_inc();
    return raw_ + 1;
}
pub fn test_34() {
    let mut reading: p4_2_class_and_function_share_name_Reading =
        p4_2_class_and_function_share_name_Reading { value: 4 };
    assert!(reading.value == 4);
    assert!(function_calls_32.with(|rc| *rc.borrow()) == 0);
    assert!(({ Reading_33(reading.value,) }) == 5);
    assert!(function_calls_32.with(|rc| *rc.borrow()) == 1);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_2_class_and_variable_share_name_Limit {
    #[offset(0)]
    pub value: i32,
}
thread_local!(
    pub static Limit_35: Value<i32> = Rc::new(RefCell::new(12));
);
pub fn test_36() {
    let mut limit: p4_2_class_and_variable_share_name_Limit =
        p4_2_class_and_variable_share_name_Limit { value: 3 };
    assert!(limit.value == 3);
    assert!(Limit_35.with(|rc| *rc.borrow()) == 12);
    Limit_35.with(|rc| *rc.borrow_mut() += limit.value);
    assert!(Limit_35.with(|rc| *rc.borrow()) == 15);
    assert!(limit.value == 3);
}
thread_local!(
    pub static int_calls_37: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static unit_calls_38: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub type p4_3_1_typedef_parameter_redeclares_function_Unit = i32;
pub const p4_3_1_typedef_parameter_redeclares_function_Unit_single:
    p4_3_1_typedef_parameter_redeclares_function_Unit = 1;
pub fn describe_39(mut unit: p4_3_1_typedef_parameter_redeclares_function_Unit) -> i32 {
    (*unit_calls_38.with(Value::clone).borrow_mut()).prefix_inc();
    return (unit as i32) + 20;
}
pub fn test_40() {
    assert!(({ describe_41(3,) }) == 13);
    assert!(int_calls_37.with(|rc| *rc.borrow()) == 1);
    assert!(unit_calls_38.with(|rc| *rc.borrow()) == 0);
    assert!(({ describe_39(p4_3_1_typedef_parameter_redeclares_function_Unit_single,) }) == 21);
    assert!(int_calls_37.with(|rc| *rc.borrow()) == 1);
    assert!(unit_calls_38.with(|rc| *rc.borrow()) == 1);
}
pub fn describe_41(mut amount: i32) -> i32 {
    (*int_calls_37.with(Value::clone).borrow_mut()).prefix_inc();
    return amount + 10;
}
thread_local!(
    pub static value_calls_42: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static pointer_calls_43: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn describe_44(mut renamed: i32) -> i32 {
    (*value_calls_42.with(Value::clone).borrow_mut()).prefix_inc();
    return renamed + 10;
}
pub fn describe_45(mut pointer: Ptr<i32>) -> i32 {
    (*pointer_calls_43.with(Value::clone).borrow_mut()).prefix_inc();
    return (pointer.read()) + 20;
}
pub fn test_46() {
    let amount: Value<i32> = Rc::new(RefCell::new(3));
    assert!(({ describe_44({ *amount.borrow() },) }) == 13);
    assert!(value_calls_42.with(|rc| *rc.borrow()) == 1);
    assert!(pointer_calls_43.with(|rc| *rc.borrow()) == 0);
    assert!(({ describe_45(amount.as_pointer(),) }) == 23);
    assert!(value_calls_42.with(|rc| *rc.borrow()) == 1);
    assert!(pointer_calls_43.with(|rc| *rc.borrow()) == 1);
}
thread_local!(
    pub static value_calls_47: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static pointer_calls_48: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn describe_49(mut value: i32) -> i32 {
    (*value_calls_47.with(Value::clone).borrow_mut()).prefix_inc();
    return value + 10;
}
pub fn describe_50(mut pointer: Ptr<i32>) -> i32 {
    (*pointer_calls_48.with(Value::clone).borrow_mut()).prefix_inc();
    return (pointer.read()) + 20;
}
pub fn test_51() {
    let amount: Value<i32> = Rc::new(RefCell::new(3));
    assert!(({ describe_49({ *amount.borrow() },) }) == 13);
    assert!(value_calls_47.with(|rc| *rc.borrow()) == 1);
    assert!(pointer_calls_48.with(|rc| *rc.borrow()) == 0);
    assert!(({ describe_50(amount.as_pointer(),) }) == 23);
    assert!(value_calls_47.with(|rc| *rc.borrow()) == 1);
    assert!(pointer_calls_48.with(|rc| *rc.borrow()) == 1);
}
thread_local!(
    pub static type_parameter_calls_52: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static value_parameter_calls_53: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn describe_54(mut value: i32) -> i32 {
    (*type_parameter_calls_52.with(Value::clone).borrow_mut()).prefix_inc();
    return value + 10;
}
pub fn describe_55() -> i32 {
    (*value_parameter_calls_53.with(Value::clone).borrow_mut()).prefix_inc();
    return 3 + 20;
}
pub fn test_56() {
    assert!(({ describe_54(3,) }) == 13);
    assert!(type_parameter_calls_52.with(|rc| *rc.borrow()) == 1);
    assert!(value_parameter_calls_53.with(|rc| *rc.borrow()) == 0);
    assert!(({ describe_55() }) == 23);
    assert!(type_parameter_calls_52.with(|rc| *rc.borrow()) == 1);
    assert!(value_parameter_calls_53.with(|rc| *rc.borrow()) == 1);
}
thread_local!(
    pub static version_calls_57: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn version_59() -> i32 {
    (*version_calls_57.with(Value::clone).borrow_mut()).prefix_inc();
    return 2;
}
thread_local!(
    pub static revision_58: Value<i32> = Rc::new(RefCell::new(40));
);
pub fn test_60() {
    assert!(({ version_59() }) == 2);
    assert!(version_calls_57.with(|rc| *rc.borrow()) == 1);
    assert!(({ version_59() }) == 2);
    assert!(version_calls_57.with(|rc| *rc.borrow()) == 2);
    assert!((revision_58.with(|v| v.as_pointer())) == (revision_58.with(|v| v.as_pointer())));
    revision_58.with(|rc| *rc.borrow_mut() = 41);
    assert!(revision_58.with(|rc| *rc.borrow()) == 41);
}
pub fn next_id_61() -> i32 {
    return *(*last_62.with(Value::clone).borrow_mut()).prefix_inc();
}
pub fn next_id_63() -> i32 {
    return *(*last_64.with(Value::clone).borrow_mut()).prefix_inc();
}
pub fn test_65() {
    assert!(({ next_id_61() }) == 1);
    assert!(({ next_id_61() }) == 2);
    assert!(({ next_id_63() }) == 1);
    assert!(({ next_id_61() }) == 3);
    assert!(({ next_id_63() }) == 2);
}
thread_local!(
    static last_62: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    static last_64: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_2()
    };
    {
        test_4()
    };
    {
        test_6()
    };
    {
        test_8()
    };
    {
        test_11()
    };
    {
        test_13()
    };
    {
        test_16()
    };
    {
        test_19()
    };
    {
        test_20()
    };
    {
        test_23()
    };
    {
        test_26()
    };
    {
        test_31()
    };
    {
        test_34()
    };
    {
        test_36()
    };
    {
        test_40()
    };
    {
        test_46()
    };
    {
        test_51()
    };
    {
        test_56()
    };
    {
        test_60()
    };
    {
        test_65()
    };
    return 0;
}
thread_local!(
    pub static disable_sized_range_66: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = level_1.with(|_| ());
    let _ = function_calls_3.with(|_| ());
    let _ = count_7.with(|_| ());
    let _ = anon_9.with(|_| ());
    let _ = explicit_calls_14.with(|_| ());
    let _ = rvalue_calls_15.with(|_| ());
    let _ = lvalue_calls_17.with(|_| ());
    let _ = rvalue_calls_18.with(|_| ());
    let _ = lvalue_calls_21.with(|_| ());
    let _ = rvalue_calls_22.with(|_| ());
    let _ = friend_calls_24.with(|_| ());
    let _ = library_calls_27.with(|_| ());
    let _ = local_calls_28.with(|_| ());
    let _ = function_calls_32.with(|_| ());
    let _ = Limit_35.with(|_| ());
    let _ = int_calls_37.with(|_| ());
    let _ = unit_calls_38.with(|_| ());
    let _ = value_calls_42.with(|_| ());
    let _ = pointer_calls_43.with(|_| ());
    let _ = value_calls_47.with(|_| ());
    let _ = pointer_calls_48.with(|_| ());
    let _ = type_parameter_calls_52.with(|_| ());
    let _ = value_parameter_calls_53.with(|_| ());
    let _ = version_calls_57.with(|_| ());
    let _ = revision_58.with(|_| ());
    let _ = disable_sized_range_66.with(|_| ());
}
