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
#[byte_size(4)]
pub struct p7_4_base_and_derived_pointer_to_member_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p7_4_base_and_derived_pointer_to_member_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct p7_4_base_and_derived_pointer_to_member_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p7_4_base_and_derived_pointer_to_member_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p7_4_base_and_derived_pointer_to_member_DeclaresValue,
    #[offset(8)]
    pub own: i32,
}
impl Upcast<p7_4_base_and_derived_pointer_to_member_Precedes>
    for p7_4_base_and_derived_pointer_to_member_InheritsValue
{
    fn upcast(
        __p: Ptr<p7_4_base_and_derived_pointer_to_member_InheritsValue>,
    ) -> Ptr<p7_4_base_and_derived_pointer_to_member_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p7_4_base_and_derived_pointer_to_member_InheritsValue>
    for p7_4_base_and_derived_pointer_to_member_Precedes
{
    fn downcast(
        __p: Ptr<p7_4_base_and_derived_pointer_to_member_Precedes>,
    ) -> Ptr<p7_4_base_and_derived_pointer_to_member_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p7_4_base_and_derived_pointer_to_member_InheritsValue>(
                offset_of_field!(
                    p7_4_base_and_derived_pointer_to_member_InheritsValue,
                    __base
                ),
            )
        })
    }
}
impl Upcast<p7_4_base_and_derived_pointer_to_member_DeclaresValue>
    for p7_4_base_and_derived_pointer_to_member_InheritsValue
{
    fn upcast(
        __p: Ptr<p7_4_base_and_derived_pointer_to_member_InheritsValue>,
    ) -> Ptr<p7_4_base_and_derived_pointer_to_member_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p7_4_base_and_derived_pointer_to_member_InheritsValue>
    for p7_4_base_and_derived_pointer_to_member_DeclaresValue
{
    fn downcast(
        __p: Ptr<p7_4_base_and_derived_pointer_to_member_DeclaresValue>,
    ) -> Ptr<p7_4_base_and_derived_pointer_to_member_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p7_4_base_and_derived_pointer_to_member_InheritsValue>(
                offset_of_field!(
                    p7_4_base_and_derived_pointer_to_member_InheritsValue,
                    __base_1
                ),
            )
        })
    }
}
pub fn test_0() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p7_4_base_and_derived_pointer_to_member_DeclaresValue,
        value
    ) as isize);
    let mut derived_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p7_4_base_and_derived_pointer_to_member_InheritsValue,
        own
    ) as isize);
    let obj: Value<p7_4_base_and_derived_pointer_to_member_InheritsValue> = Rc::new(RefCell::new(
        <p7_4_base_and_derived_pointer_to_member_InheritsValue>::default(),
    ));
    (*obj.borrow_mut()).__base.preceding = 1;
    (*obj.borrow_mut()).__base_1.value = 2;
    (*obj.borrow_mut()).own = 3;
    let mut choose_base: bool = true;
    assert!(
        (((obj.as_pointer())
            .member::<i32>(
                (if choose_base {
                    (base_pm).convert(
                        ((offset_of_field!(
                            p7_4_base_and_derived_pointer_to_member_InheritsValue,
                            __base_1
                        )) as isize),
                    )
                } else {
                    derived_pm
                })
            )
            .read())
            == 2)
    );
    choose_base = false;
    assert!(
        (((obj.as_pointer())
            .member::<i32>(
                (if choose_base {
                    (base_pm).convert(
                        ((offset_of_field!(
                            p7_4_base_and_derived_pointer_to_member_InheritsValue,
                            __base_1
                        )) as isize),
                    )
                } else {
                    derived_pm
                })
            )
            .read())
            == 3)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
