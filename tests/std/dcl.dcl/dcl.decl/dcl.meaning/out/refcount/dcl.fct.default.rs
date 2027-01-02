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
    pub static disable_sized_range_1: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static scaled_calls_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static rate_3: Value<i32> = Rc::new(RefCell::new(1));
);
pub fn scaled_4(mut amount: i32) -> i32 {
    (*scaled_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
    return amount * 10;
}
pub fn total_5(mut base: i32) -> i32 {
    return base;
}
pub fn test_6() {
    rate_3.with(|rc| *rc.borrow_mut() = 2);
    {
        let mut rate: i32 = 3;
        assert!(({ total_5({ scaled_4(rate_3.with(|rc| *rc.borrow()),) },) }) == 20);
        assert!(scaled_calls_2.with(|rc| *rc.borrow()) == 1);
        assert!(rate == 3);
    }
    assert!(({ total_5(5,) }) == 5);
    assert!(scaled_calls_2.with(|rc| *rc.borrow()) == 1);
}
thread_local!(
    pub static next_ticket_calls_7: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn next_ticket_8() -> i32 {
    return (*(*next_ticket_calls_7.with(Value::clone).borrow_mut()).prefix_inc()) * 100;
}
pub fn issue_9(mut ticket: i32) -> i32 {
    return ticket;
}
pub fn test_10() {
    assert!(next_ticket_calls_7.with(|rc| *rc.borrow()) == 0);
    assert!(({ issue_9({ next_ticket_8() },) }) == 100);
    assert!(next_ticket_calls_7.with(|rc| *rc.borrow()) == 1);
    assert!(({ issue_9(7,) }) == 7);
    assert!(next_ticket_calls_7.with(|rc| *rc.borrow()) == 1);
    assert!(({ issue_9({ next_ticket_8() },) }) == 200);
    assert!(next_ticket_calls_7.with(|rc| *rc.borrow()) == 2);
}
thread_local!(
    pub static step_11: Value<i32> = Rc::new(RefCell::new(100));
);
thread_local!(
    pub static step_12: Value<i32> = Rc::new(RefCell::new(4));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p9_static_member_hides_namespace_variable_HasStaticStep {
    #[offset(0)]
    pub total: i32,
}
impl p9_static_member_hides_namespace_variable_HasStaticStep {
    pub fn advance(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return field!(this, total).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p9_static_member_hides_namespace_variable_HasStaticStep {
    fn default() -> Self {
        { p9_static_member_hides_namespace_variable_HasStaticStep { total: 1 } }
    }
}
pub fn test_13() {
    let object: Value<p9_static_member_hides_namespace_variable_HasStaticStep> = Rc::new(
        RefCell::new(<p9_static_member_hides_namespace_variable_HasStaticStep>::default()),
    );
    assert!(
        ({
            p9_static_member_hides_namespace_variable_HasStaticStep::advance(
                LvalueRef::bind(object.as_pointer()),
                step_12.with(|rc| *rc.borrow()),
            )
        }) == 5
    );
    step_12.with(|rc| *rc.borrow_mut() = 6);
    assert!(
        ({
            p9_static_member_hides_namespace_variable_HasStaticStep::advance(
                LvalueRef::bind(object.as_pointer()),
                step_12.with(|rc| *rc.borrow()),
            )
        }) == 11
    );
    assert!(
        ({
            p9_static_member_hides_namespace_variable_HasStaticStep::advance(
                LvalueRef::bind(object.as_pointer()),
                2,
            )
        }) == 13
    );
    assert!(step_11.with(|rc| *rc.borrow()) == 100);
}
thread_local!(
    pub static defaults_evaluated_14: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn count_default_15() -> i32 {
    return *(*defaults_evaluated_14.with(Value::clone).borrow_mut()).prefix_inc();
}
pub fn combine_16(mut first: i32, mut second: i32) -> i32 {
    return (first * 100) + second;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p9_evaluated_each_time_called_Widget {
    #[offset(0)]
    pub id: i32,
}
impl p9_evaluated_each_time_called_Widget {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
}
thread_local!(
    static base_17: Value<i32> = Rc::new(RefCell::new(10));
);
pub type anon_18 = u32;
pub const anon_18_kBonus: anon_18 = 5;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p9_evaluated_each_time_called_Account {
    #[offset(0)]
    pub balance: i32,
}
impl p9_evaluated_each_time_called_Account {
    fn twice(mut value: i32) -> i32 {
        return 2 * value;
    }
    pub fn deposit(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, balance).with_mut(|__v| *__v = *__v + amount)
        };
        return field!(this, balance).read();
    }
    pub fn set_base(mut value: i32) {
        base_17.with(|rc| *rc.borrow_mut() = value);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p9_evaluated_each_time_called_Account {
    fn default() -> Self {
        { p9_evaluated_each_time_called_Account { balance: 0 } }
    }
}
pub fn test_19() {
    defaults_evaluated_14.with(|rc| *rc.borrow_mut() = 0);
    assert!(({ combine_16(1, { count_default_15() },) }) == 101);
    assert!(({ combine_16(2, { count_default_15() },) }) == 202);
    assert!(({ combine_16(3, 9,) }) == 309);
    assert!(defaults_evaluated_14.with(|rc| *rc.borrow()) == 2);
    let mut first: i32 = 0;
    assert!(({ combine_16(*first.prefix_inc(), { count_default_15() },) }) == 103);
    assert!(first == 1);
    assert!(defaults_evaluated_14.with(|rc| *rc.borrow()) == 3);
    object!(
        a,
        p9_evaluated_each_time_called_Widget::constructor_1({ count_default_15() })
    );
    object!(b, p9_evaluated_each_time_called_Widget::constructor_1(40));
    object!(
        c,
        p9_evaluated_each_time_called_Widget::constructor_1({ count_default_15() })
    );
    assert!({ (*a.borrow()).id } == 4);
    assert!({ (*b.borrow()).id } == 40);
    assert!({ (*c.borrow()).id } == 5);
    assert!(defaults_evaluated_14.with(|rc| *rc.borrow()) == 5);
    let account: Value<p9_evaluated_each_time_called_Account> = Rc::new(RefCell::new(
        <p9_evaluated_each_time_called_Account>::default(),
    ));
    assert!(
        ({
            p9_evaluated_each_time_called_Account::deposit(
                LvalueRef::bind(account.as_pointer()),
                ({ p9_evaluated_each_time_called_Account::twice(base_17.with(|rc| *rc.borrow())) })
                    + (anon_18_kBonus as i32),
            )
        }) == 25
    );
    {
        p9_evaluated_each_time_called_Account::set_base(1)
    };
    assert!(
        ({
            p9_evaluated_each_time_called_Account::deposit(
                LvalueRef::bind(account.as_pointer()),
                ({ p9_evaluated_each_time_called_Account::twice(base_17.with(|rc| *rc.borrow())) })
                    + (anon_18_kBonus as i32),
            )
        }) == 32
    );
    assert!(
        ({
            p9_evaluated_each_time_called_Account::deposit(LvalueRef::bind(account.as_pointer()), 3)
        }) == 35
    );
}
pub fn add_20(mut a: i32, mut b: i32) -> i32 {
    return a + b;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p9_not_part_of_the_type_Scale {}
impl p9_not_part_of_the_type_Scale {
    pub fn times(mut a: i32, mut b: i32) -> i32 {
        return a * b;
    }
}
pub fn descending_21(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } > { b.read() };
}
pub fn test_22() {
    let mut p: FnPtr<fn(i32, i32) -> i32> = FnPtr::<fn(i32, i32) -> i32>::new(add_20);
    let mut q: FnPtr<fn(i32, i32) -> i32> = FnPtr::<fn(i32, i32) -> i32>::new(add_20);
    assert!({ (p).clone() } == { (q).clone() });
    assert!(({ p.call(1, 5,) }) == 6);
    assert!(({ q.call(2, 5,) }) == 7);
    assert!(({ add_20(1, 2,) }) == 3);
    let mut s: FnPtr<fn(i32, i32) -> i32> =
        FnPtr::<fn(i32, i32) -> i32>::new(p9_not_part_of_the_type_Scale::times);
    assert!(({ s.call(2, 5,) }) == 10);
    assert!(({ p9_not_part_of_the_type_Scale::times(2, 3,) }) == 6);
    object!(mut values, CxxVector<i32>, |values| CxxVector::construct(
        values,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([3, -1_i32, 4, 1, 5,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    stable_sort(
        ((Rc::new(RefCell::new((values).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((values).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool,
        >::new(descending_21))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(((values).element(0_usize).read()) == 5);
    assert!(((values).element(1_usize).read()) == 4);
    assert!(((values).element(2_usize).read()) == 3);
    assert!(((values).element(3_usize).read()) == 1);
    assert!(((values).element(4_usize).read()) == -1_i32);
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!({
            temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_1 = Rc::new(RefCell::new(0)));
            descending_21(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !({
                temporary!(__tmp_2 = Rc::new(RefCell::new(-1_i32)));
                temporary!(__tmp_3 = Rc::new(RefCell::new(0)));
                descending_21(
                    LvalueRef::bind(__tmp_2.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_6()
    };
    {
        test_10()
    };
    {
        test_13()
    };
    {
        test_19()
    };
    {
        test_22()
    };
    return 0;
}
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
    let _ = disable_sized_range_1.with(|_| ());
    let _ = scaled_calls_2.with(|_| ());
    let _ = rate_3.with(|_| ());
    let _ = next_ticket_calls_7.with(|_| ());
    let _ = step_11.with(|_| ());
    let _ = step_12.with(|_| ());
    let _ = defaults_evaluated_14.with(|_| ());
    let _ = base_17.with(|_| ());
}
