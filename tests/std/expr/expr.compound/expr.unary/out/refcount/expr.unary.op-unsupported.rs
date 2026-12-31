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
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn as_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn as_unsigned(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p3_1_anonymous_union_member_HasAnonymousUnion {
    #[offset(0)]
    pub before: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub anon_0: anon_0,
}
pub fn test_1() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p3_1_anonymous_union_member_HasAnonymousUnion,
        anon_0
    ) as isize);
    let obj: Value<p3_1_anonymous_union_member_HasAnonymousUnion> = Rc::new(RefCell::new(
        <p3_1_anonymous_union_member_HasAnonymousUnion>::default(),
    ));
    (*obj.borrow_mut()).before = 1;
    anon_0::as_int(field_ptr!(obj.as_pointer(), anon_0)).write(2);
    assert!((((obj.as_pointer()).member::<i32>(pm).read()) == 2));
    (obj.as_pointer()).member::<i32>(pm).write(3);
    assert!(((anon_0::as_int(field_ptr!(obj.as_pointer(), anon_0)).read()) == 3));
    assert!(({ (*obj.borrow()).before } == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p3_1_member_named_through_derived_class_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p3_1_member_named_through_derived_class_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p3_1_member_named_through_derived_class_DeclaresValue,
    #[offset(4)]
    pub own: i32,
}
impl Upcast<p3_1_member_named_through_derived_class_DeclaresValue>
    for p3_1_member_named_through_derived_class_InheritsValue
{
    fn upcast(
        __p: Ptr<p3_1_member_named_through_derived_class_InheritsValue>,
    ) -> Ptr<p3_1_member_named_through_derived_class_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p3_1_member_named_through_derived_class_InheritsValue>
    for p3_1_member_named_through_derived_class_DeclaresValue
{
    fn downcast(
        __p: Ptr<p3_1_member_named_through_derived_class_DeclaresValue>,
    ) -> Ptr<p3_1_member_named_through_derived_class_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p3_1_member_named_through_derived_class_InheritsValue>(
                offset_of_field!(
                    p3_1_member_named_through_derived_class_InheritsValue,
                    __base
                ),
            )
        })
    }
}
pub fn test_2() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p3_1_member_named_through_derived_class_DeclaresValue,
        value
    ) as isize);
    let base: Value<p3_1_member_named_through_derived_class_DeclaresValue> = Rc::new(RefCell::new(
        p3_1_member_named_through_derived_class_DeclaresValue { value: 3 },
    ));
    assert!((((base.as_pointer()).member::<i32>(pm).read()) == 3));
    let derived: Value<p3_1_member_named_through_derived_class_InheritsValue> = Rc::new(
        RefCell::new(p3_1_member_named_through_derived_class_InheritsValue {
            __base: p3_1_member_named_through_derived_class_DeclaresValue { value: 4 },
            own: 5,
        }),
    );
    assert!(
        (((field_ptr!(derived.as_pointer(), __base))
            .member::<i32>(pm)
            .read())
            == 4)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
