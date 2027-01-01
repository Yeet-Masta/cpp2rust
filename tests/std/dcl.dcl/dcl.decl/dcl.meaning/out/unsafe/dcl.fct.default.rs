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
pub static mut scaled_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut rate_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub unsafe fn scaled_3(mut amount: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut scaled_calls_1)).prefix_inc();
    return (amount) * (10);
}
pub unsafe fn total_4(mut base: i32) -> i32 {
    return base;
}
pub unsafe fn test_5() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut rate_2)) = 2;
    {
        let mut rate: i32 = 3;
        assert!(
            (total_4(scaled_3(*std::cell::LazyCell::force_mut(
                &mut *&raw mut rate_2
            ),),))
                == (20)
        );
        assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut scaled_calls_1)) == (1));
        assert!((rate) == (3));
    }
    assert!((total_4(5,)) == (5));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut scaled_calls_1)) == (1));
}
pub static mut next_ticket_calls_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn next_ticket_7() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut next_ticket_calls_6)).prefix_inc())
        * (100);
}
pub unsafe fn issue_8(mut ticket: i32) -> i32 {
    return ticket;
}
pub unsafe fn test_9() {
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut next_ticket_calls_6)) == (0));
    assert!((issue_8(next_ticket_7(),)) == (100));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut next_ticket_calls_6)) == (1));
    assert!((issue_8(7,)) == (7));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut next_ticket_calls_6)) == (1));
    assert!((issue_8(next_ticket_7(),)) == (200));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut next_ticket_calls_6)) == (2));
}
pub static mut step_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
pub static mut step_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p9_static_member_hides_namespace_variable_HasStaticStep {
    pub total: i32,
}
impl p9_static_member_hides_namespace_variable_HasStaticStep {
    pub unsafe fn advance(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_ptr() as *mut p9_static_member_hides_namespace_variable_HasStaticStep;
        (*this).total += amount;
        return (*this).total;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p9_static_member_hides_namespace_variable_HasStaticStep {
    fn default() -> Self {
        unsafe { p9_static_member_hides_namespace_variable_HasStaticStep { total: 1 } }
    }
}
pub unsafe fn test_12() {
    let mut object: p9_static_member_hides_namespace_variable_HasStaticStep =
        <p9_static_member_hides_namespace_variable_HasStaticStep>::default();
    assert!(
        (p9_static_member_hides_namespace_variable_HasStaticStep::advance(
            LvalueRef::bind(&raw mut object),
            *std::cell::LazyCell::force_mut(&mut *&raw mut step_11),
        )) == (5)
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut step_11)) = 6;
    assert!(
        (p9_static_member_hides_namespace_variable_HasStaticStep::advance(
            LvalueRef::bind(&raw mut object),
            *std::cell::LazyCell::force_mut(&mut *&raw mut step_11),
        )) == (11)
    );
    assert!(
        (p9_static_member_hides_namespace_variable_HasStaticStep::advance(
            LvalueRef::bind(&raw mut object),
            2,
        )) == (13)
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut step_10)) == (100));
}
pub static mut defaults_evaluated_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn count_default_14() -> i32 {
    return *(*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_evaluated_13)).prefix_inc();
}
pub unsafe fn combine_15(mut first: i32, mut second: i32) -> i32 {
    return ((first) * (100)) + (second);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p9_evaluated_each_time_called_Widget {
    pub id: i32,
}
impl p9_evaluated_each_time_called_Widget {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
}
static mut base_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 10 });
pub type anon_17 = u32;
pub const anon_17_kBonus: anon_17 = 5;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p9_evaluated_each_time_called_Account {
    pub balance: i32,
}
impl p9_evaluated_each_time_called_Account {
    unsafe fn twice(mut value: i32) -> i32 {
        return (2) * (value);
    }
    pub unsafe fn deposit(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_ptr() as *mut p9_evaluated_each_time_called_Account;
        (*this).balance += amount;
        return (*this).balance;
    }
    pub unsafe fn set_base(mut value: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut base_16)) = value;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p9_evaluated_each_time_called_Account {
    fn default() -> Self {
        unsafe { p9_evaluated_each_time_called_Account { balance: 0 } }
    }
}
pub unsafe fn test_18() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_evaluated_13)) = 0;
    assert!((combine_15(1, count_default_14(),)) == (101));
    assert!((combine_15(2, count_default_14(),)) == (202));
    assert!((combine_15(3, 9,)) == (309));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_evaluated_13)) == (2));
    let mut first: i32 = 0;
    assert!((combine_15(*first.prefix_inc(), count_default_14(),)) == (103));
    assert!((first) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_evaluated_13)) == (3));
    object!(
        a,
        p9_evaluated_each_time_called_Widget::constructor_1(count_default_14())
    );
    object!(b, p9_evaluated_each_time_called_Widget::constructor_1(40));
    object!(
        c,
        p9_evaluated_each_time_called_Widget::constructor_1(count_default_14())
    );
    assert!((a.id) == (4));
    assert!((b.id) == (40));
    assert!((c.id) == (5));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_evaluated_13)) == (5));
    let mut account: p9_evaluated_each_time_called_Account =
        <p9_evaluated_each_time_called_Account>::default();
    assert!(
        (p9_evaluated_each_time_called_Account::deposit(
            LvalueRef::bind(&raw mut account),
            (p9_evaluated_each_time_called_Account::twice(*std::cell::LazyCell::force_mut(
                &mut *&raw mut base_16
            ),)) + (anon_17_kBonus as i32),
        )) == (25)
    );
    p9_evaluated_each_time_called_Account::set_base(1);
    assert!(
        (p9_evaluated_each_time_called_Account::deposit(
            LvalueRef::bind(&raw mut account),
            (p9_evaluated_each_time_called_Account::twice(*std::cell::LazyCell::force_mut(
                &mut *&raw mut base_16
            ),)) + (anon_17_kBonus as i32),
        )) == (32)
    );
    assert!(
        (p9_evaluated_each_time_called_Account::deposit(LvalueRef::bind(&raw mut account), 3,))
            == (35)
    );
}
pub unsafe fn add_19(mut a: i32, mut b: i32) -> i32 {
    return (a) + (b);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p9_not_part_of_the_type_Scale {
    __empty: EmptyObject,
}
impl p9_not_part_of_the_type_Scale {
    pub unsafe fn times(mut a: i32, mut b: i32) -> i32 {
        return (a) * (b);
    }
}
pub unsafe fn descending_20(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) > (*b);
}
pub unsafe fn test_21() {
    let mut p: Option<unsafe fn(i32, i32) -> i32> = Some(add_19 as unsafe fn(i32, i32) -> i32);
    let mut q: Option<unsafe fn(i32, i32) -> i32> = Some(add_19 as unsafe fn(i32, i32) -> i32);
    assert!((p) == (q));
    assert!(((p).unwrap()(1, 5,)) == (6));
    assert!(((q).unwrap()(2, 5,)) == (7));
    assert!((add_19(1, 2,)) == (3));
    let mut s: Option<unsafe fn(i32, i32) -> i32> =
        Some(p9_not_part_of_the_type_Scale::times as unsafe fn(i32, i32) -> i32);
    assert!(((s).unwrap()(2, 5,)) == (10));
    assert!((p9_not_part_of_the_type_Scale::times(2, 3,)) == (6));
    object!(values, CxxVector<i32>, |values| Constructor::construct(
        values,
        (
            (&mut (CxxInitializerList::new(&mut ([3, -1_i32, 4, 1, 5,]) as *const i32, 5)))
                .bind_parameter_object(),
        )
    ));
    stable_sort(
        (&mut ((values).begin())).bind_parameter_object(),
        (&mut ((values).end())).bind_parameter_object(),
        (&mut (Some(
            descending_20 as unsafe fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool,
        )))
            .bind_parameter_object(),
    );
    assert!((*(values).element(0_usize)) == (5));
    assert!((*(values).element(1_usize)) == (4));
    assert!((*(values).element(2_usize)) == (3));
    assert!((*(values).element(3_usize)) == (1));
    assert!((*(values).element(4_usize)) == (-1_i32));
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!({
            temporary!(__tmp_0 = 1);
            temporary!(__tmp_1 = 0);
            descending_20(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        })
    };
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        assert!(
            !({
                temporary!(__tmp_2 = -1_i32);
                temporary!(__tmp_3 = 0);
                descending_20(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(&mut __tmp_3))
            })
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_5();
    test_9();
    test_12();
    test_18();
    test_21();
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const scaled_calls_1);
    std::cell::LazyCell::force(&*&raw const rate_2);
    std::cell::LazyCell::force(&*&raw const next_ticket_calls_6);
    std::cell::LazyCell::force(&*&raw const step_10);
    std::cell::LazyCell::force(&*&raw const step_11);
    std::cell::LazyCell::force(&*&raw const defaults_evaluated_13);
    std::cell::LazyCell::force(&*&raw const base_16);
}
