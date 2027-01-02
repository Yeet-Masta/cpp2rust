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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_arrow_star_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn test_1() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p3_arrow_star_HasTwoInts,
        second
    ) as isize);
    let mut obj: p3_arrow_star_HasTwoInts = p3_arrow_star_HasTwoInts {
        first: 3,
        second: 4,
    };
    let mut p: *mut p3_arrow_star_HasTwoInts = &mut obj as *mut p3_arrow_star_HasTwoInts;
    assert!((*(p).wrapping_byte_offset((pm).offset()).cast::<i32>()) == (4));
    (*(p).wrapping_byte_offset((pm).offset()).cast::<i32>()) = 5;
    assert!((obj.second) == (5));
    assert!((obj.first) == (3));
    assert!(
        (&mut (*(p).wrapping_byte_offset((pm).offset()).cast::<i32>()) as *mut i32)
            == (&mut (*(&mut (*p) as *mut p3_arrow_star_HasTwoInts)
                .wrapping_byte_offset((pm).offset())
                .cast::<i32>()) as *mut i32)
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_object_expression_sequenced_first_HasValue {
    pub value: i32,
}
pub static mut sequence_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut object_stamp_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut member_stamp_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut object_5: std::cell::LazyCell<p4_object_expression_sequenced_first_HasValue> =
    std::cell::LazyCell::new(|| unsafe {
        p4_object_expression_sequenced_first_HasValue { value: 7 }
    });
pub unsafe fn select_object_6() -> LvalueRef<p4_object_expression_sequenced_first_HasValue> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut object_stamp_3)) =
        *(*std::cell::LazyCell::force_mut(&mut *&raw mut sequence_2)).prefix_inc();
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut object_5)));
}
pub unsafe fn select_member_7() -> DataMemberPointer {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut member_stamp_4)) =
        *(*std::cell::LazyCell::force_mut(&mut *&raw mut sequence_2)).prefix_inc();
    return DataMemberPointer::from_offset(::std::mem::offset_of!(
        p4_object_expression_sequenced_first_HasValue,
        value
    ) as isize);
}
pub unsafe fn test_8() {
    assert!(
        (*((select_object_6()).as_ptr() as *mut p4_object_expression_sequenced_first_HasValue)
            .wrapping_byte_offset((select_member_7()).offset())
            .cast::<i32>())
            == (7)
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut object_stamp_3)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut member_stamp_4)) == (2));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_data_member_of_lvalue_is_lvalue_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn test_9() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p6_data_member_of_lvalue_is_lvalue_HasTwoInts,
        second
    ) as isize);
    let mut obj: p6_data_member_of_lvalue_is_lvalue_HasTwoInts =
        p6_data_member_of_lvalue_is_lvalue_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!(
        (&mut (*(&mut obj as *mut p6_data_member_of_lvalue_is_lvalue_HasTwoInts)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>()) as *mut i32)
            == (&mut obj.second as *mut i32)
    );
    let ref_: *mut i32 = &mut (*(&mut obj as *mut p6_data_member_of_lvalue_is_lvalue_HasTwoInts)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>());
    (*ref_) = 5;
    assert!((obj.second) == (5));
    assert!((obj.first) == (3));
}
pub static mut copyCount_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moveCount_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible)]
pub struct p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves {
    __empty: EmptyObject,
}
impl p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>>,
    ) {
        let _a0 = _a0.as_ptr() as *const p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_10)).prefix_inc();
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>,
    ) {
        let _a0 = _a0.as_ptr() as *mut p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moveCount_11)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible)]
pub struct p6_data_member_of_rvalue_is_xvalue_HoldsCounted {
    pub member: p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves,
}
impl p6_data_member_of_rvalue_is_xvalue_HoldsCounted {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p6_data_member_of_rvalue_is_xvalue_HoldsCounted>>,
    ) {
        let _a0 = _a0.as_ptr() as *const p6_data_member_of_rvalue_is_xvalue_HoldsCounted;
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_2(
            &raw mut (*this).member,
            LvalueRef::bind(&(*_a0).member),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p6_data_member_of_rvalue_is_xvalue_HoldsCounted>,
    ) {
        let _a0 = _a0.as_ptr() as *mut p6_data_member_of_rvalue_is_xvalue_HoldsCounted;
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_3(
            &raw mut (*this).member,
            RvalueRef::bind(&mut (*_a0).member),
        );
    }
}
pub unsafe fn test_12() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p6_data_member_of_rvalue_is_xvalue_HoldsCounted,
        member
    ) as isize);
    let mut holder: p6_data_member_of_rvalue_is_xvalue_HoldsCounted =
        <p6_data_member_of_rvalue_is_xvalue_HoldsCounted>::default();
    object!(
        from_lvalue,
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_2(LvalueRef::bind(
            &(*(&mut holder as *mut p6_data_member_of_rvalue_is_xvalue_HoldsCounted)
                .wrapping_byte_offset((pm).offset())
                .cast::<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>())
        ))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_10)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut moveCount_11)) == (0));
    object!(
        from_xvalue,
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_3(RvalueRef::bind(
            &mut (*(&mut holder as *mut p6_data_member_of_rvalue_is_xvalue_HoldsCounted)
                .wrapping_byte_offset((pm).offset())
                .cast::<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>())
        ))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_10)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut moveCount_11)) == (1));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_8();
    test_9();
    test_12();
    return 0;
}
pub static mut disable_sized_range_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const sequence_2);
    std::cell::LazyCell::force(&*&raw const object_stamp_3);
    std::cell::LazyCell::force(&*&raw const member_stamp_4);
    std::cell::LazyCell::force(&*&raw const object_5);
    std::cell::LazyCell::force(&*&raw const copyCount_10);
    std::cell::LazyCell::force(&*&raw const moveCount_11);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_13);
}
