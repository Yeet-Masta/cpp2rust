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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p3_arrow_star_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn test_1() {
    let mut pm: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(p3_arrow_star_HasTwoInts, second) as isize);
    let obj: Value<p3_arrow_star_HasTwoInts> = Rc::new(RefCell::new(p3_arrow_star_HasTwoInts {
        first: 3,
        second: 4,
    }));
    let mut p: Ptr<p3_arrow_star_HasTwoInts> = obj.as_pointer();
    assert!(((p).member::<i32>(pm).read()) == 4);
    (p).member::<i32>(pm).write(5);
    assert!({ (*obj.borrow()).second } == 5);
    assert!({ (*obj.borrow()).first } == 3);
    assert!(((p).member::<i32>(pm)) == ((p).member::<i32>(pm)));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_object_expression_sequenced_first_HasValue {
    #[offset(0)]
    pub value: i32,
}
thread_local!(
    pub static sequence_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static object_stamp_3: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static member_stamp_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static object_5: Value<p4_object_expression_sequenced_first_HasValue> = Rc::new(
        RefCell::new(p4_object_expression_sequenced_first_HasValue { value: 7 }),
    );
);
pub fn select_object_6() -> LvalueRef<p4_object_expression_sequenced_first_HasValue> {
    object_stamp_3.with(|rc| {
        *rc.borrow_mut() = { *(*sequence_2.with(Value::clone).borrow_mut()).prefix_inc() }
    });
    return LvalueRef::bind(object_5.with(|v| v.as_pointer()));
}
pub fn select_member_7() -> DataMemberPointer {
    member_stamp_4.with(|rc| {
        *rc.borrow_mut() = { *(*sequence_2.with(Value::clone).borrow_mut()).prefix_inc() }
    });
    return DataMemberPointer::from_offset(offset_of_field!(
        p4_object_expression_sequenced_first_HasValue,
        value
    ) as isize);
}
pub fn test_8() {
    assert!(
        ((({ select_object_6() }).as_pointer())
            .member::<i32>({ select_member_7() })
            .read())
            == 7
    );
    assert!(object_stamp_3.with(|rc| *rc.borrow()) == 1);
    assert!(member_stamp_4.with(|rc| *rc.borrow()) == 2);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_data_member_of_lvalue_is_lvalue_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn test_9() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p6_data_member_of_lvalue_is_lvalue_HasTwoInts,
        second
    ) as isize);
    let obj: Value<p6_data_member_of_lvalue_is_lvalue_HasTwoInts> = Rc::new(RefCell::new(
        p6_data_member_of_lvalue_is_lvalue_HasTwoInts {
            first: 3,
            second: 4,
        },
    ));
    assert!(((obj.as_pointer()).member::<i32>(pm)) == (field_ptr!(obj.as_pointer(), second)));
    let ref_: Ptr<i32> = (obj.as_pointer()).member::<i32>(pm);
    ref_.write(5);
    assert!({ (*obj.borrow()).second } == 5);
    assert!({ (*obj.borrow()).first } == 3);
}
thread_local!(
    pub static copyCount_10: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moveCount_11: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves {}
impl p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>>,
    ) {
        let _a0 = _a0.const_cast();
        (*copyCount_10.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>,
    ) {
        let _a0 = _a0.as_pointer();
        (*moveCount_11.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct p6_data_member_of_rvalue_is_xvalue_HoldsCounted {
    #[offset(0)]
    #[byte_size(1)]
    pub member: p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves,
}
impl p6_data_member_of_rvalue_is_xvalue_HoldsCounted {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p6_data_member_of_rvalue_is_xvalue_HoldsCounted>>,
    ) {
        let _a0 = _a0.const_cast();
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_2(
            field_ptr!(this, member),
            LvalueRef::bind(field_ptr!(_a0, member)),
        );
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p6_data_member_of_rvalue_is_xvalue_HoldsCounted>,
    ) {
        let _a0 = _a0.as_pointer();
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_3(
            field_ptr!(this, member),
            RvalueRef::bind(field_ptr!(_a0, member)),
        );
    }
}
pub fn test_12() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p6_data_member_of_rvalue_is_xvalue_HoldsCounted,
        member
    ) as isize);
    let holder: Value<p6_data_member_of_rvalue_is_xvalue_HoldsCounted> = Rc::new(RefCell::new(
        <p6_data_member_of_rvalue_is_xvalue_HoldsCounted>::default(),
    ));
    object!(
        from_lvalue,
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_2(LvalueRef::bind(
            (holder.as_pointer())
                .member::<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>(pm)
        ))
    );
    assert!(copyCount_10.with(|rc| *rc.borrow()) == 1);
    assert!(moveCount_11.with(|rc| *rc.borrow()) == 0);
    object!(
        from_xvalue,
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_3(RvalueRef::bind(
            (holder.as_pointer())
                .member::<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>(pm)
        ))
    );
    assert!(copyCount_10.with(|rc| *rc.borrow()) == 1);
    assert!(moveCount_11.with(|rc| *rc.borrow()) == 1);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1()
    };
    {
        test_8()
    };
    {
        test_9()
    };
    {
        test_12()
    };
    return 0;
}
thread_local!(
    pub static disable_sized_range_13: Value<bool> = Rc::new(RefCell::new(false));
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
    let _ = sequence_2.with(|_| ());
    let _ = object_stamp_3.with(|_| ());
    let _ = member_stamp_4.with(|_| ());
    let _ = object_5.with(|_| ());
    let _ = copyCount_10.with(|_| ());
    let _ = moveCount_11.with(|_| ());
    let _ = disable_sized_range_13.with(|_| ());
}
