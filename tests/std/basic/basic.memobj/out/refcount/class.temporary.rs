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
    pub static destroyed_2: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static destructions_3: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static constructions_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn reset_5() {
    destructions_3.with(|rc| *rc.borrow_mut() = 0);
    constructions_4.with(|rc| *rc.borrow_mut() = 0);
}
pub fn count_6() -> i32 {
    return destructions_3.with(|rc| *rc.borrow());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub id: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
        (*constructions_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, id).read();
    }
    pub fn bump(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, id).with_mut(|__v| __v.prefix_inc().clone());
    }
}
impl Destructible for Tracked {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destroyed_2.with(Value::clone).borrow_mut())
            [((*destructions_3.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            field!(this, id).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Source {
    #[offset(0)]
    pub id: i32,
}
impl Source {
    pub fn to_Tracked(this: LvalueRef<Const<Self>>, __return: Ptr<Tracked>) {
        let this = this.const_cast();
        Tracked::constructor_1(__return.clone(), field!(this, id).read());
        return;
    }
}
impl Destructible for Source {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destroyed_2.with(Value::clone).borrow_mut())
            [((*destructions_3.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            -field!(this, id).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Plain {
    #[offset(0)]
    pub id: i32,
}
impl Destructible for Plain {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destroyed_2.with(Value::clone).borrow_mut())
            [((*destructions_3.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            field!(this, id).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Nested {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: Plain,
    #[offset(4)]
    pub other: i32,
}
pub fn operator_lt_7(left: LvalueRef<Const<Tracked>>, right: LvalueRef<Const<Tracked>>) -> bool {
    let left = left.const_cast();
    let right = right.const_cast();
    return { field!(left, id).read() } < { field!(right, id).read() };
}
pub fn operator_add_8(left: LvalueRef<Const<Tracked>>, right: LvalueRef<Const<Tracked>>) -> i32 {
    let left = left.const_cast();
    let right = right.const_cast();
    return { field!(left, id).read() } + { field!(right, id).read() };
}
pub fn make_9(__return: Ptr<Tracked>, mut id: i32) {
    Tracked::constructor_1(__return.clone(), id);
    return;
}
pub fn make_plain_10(__return: Ptr<Plain>, mut id: i32) {
    __return.write(Plain { id: id });
    return;
}
pub fn make_nested_11(__return: Ptr<Nested>, mut id: i32) {
    __return.write(Nested {
        inner: Plain { id: id },
        other: 0,
    });
    return;
}
pub fn plain_id_of_12(plain: LvalueRef<Const<Plain>>) -> i32 {
    let plain = plain.const_cast();
    return field!(plain, id).read();
}
pub fn id_of_13(tracked: LvalueRef<Const<Tracked>>) -> i32 {
    let tracked = tracked.const_cast();
    return field!(tracked, id).read();
}
pub fn identity_14(tracked: LvalueRef<Const<Tracked>>) -> LvalueRef<Const<Tracked>> {
    let tracked = tracked.const_cast();
    return LvalueRef::bind((tracked).clone());
}
pub fn same_15(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let value = value.const_cast();
    return LvalueRef::bind((value).clone());
}
pub fn test_16() {
    {
        reset_5()
    };
    let mut seen: i32 = {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(5)));
            same_15(LvalueRef::bind(__tmp_0.as_pointer()))
        })
        .const_cast()
        .read()
    };
    assert!(seen == 5);
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        seen = ({
            temporary!(__tmp_1 = Rc::new(RefCell::new(2.5_f64 as i32)));
            same_15(LvalueRef::bind(__tmp_1.as_pointer()))
        })
        .const_cast()
        .read()
    };
    assert!(seen == 2);
    let mut alive: bool = {
        temporary!(__tmp_2: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_2, Tracked::constructor_1(__tmp_2.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_2.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    {
        object!(local, Tracked::constructor_1(7));
        {
            temporary!(__tmp_3: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            alive = (({
                temporary!(__tmp_3 = Rc::new(RefCell::new((*local.borrow()).clone())));
                id_of_13(LvalueRef::bind(__tmp_3.as_pointer()))
            }) == 7)
                && (({ count_6() }) == 1)
        };
        assert!(
            (alive)
                && (({ count_6() }) == 2)
                && (({
                    let __idx0 = (1) as usize;
                    destroyed_2.with(|rc| rc.borrow()[__idx0])
                }) == 7)
        );
    }
}
pub fn test_17() {
    {
        reset_5()
    };
    let mut id: i32 = {
        temporary!(__tmp_4: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(
            temporary!(__tmp_4, Tracked::constructor_1(__tmp_4.as_pointer(), 1)),
            id
        )
        .read()
    };
    assert!((id == 1) && (({ count_6() }) == 1));
    let mut alive: bool = {
        temporary!(__tmp_5: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            Tracked::get(LvalueRef::bind(temporary!(__tmp_5, {
                make_9(__tmp_5.as_pointer(), 2)
            })))
        }) == 2)
            && (({ count_6() }) == 1)
    };
    assert!(alive);
    assert!(
        (({ count_6() }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
    let mut bumped: i32 = {
        temporary!(__tmp_6: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Tracked::bump(LvalueRef::bind(temporary!(__tmp_6, {
                make_9(__tmp_6.as_pointer(), 3)
            })))
        }
    };
    assert!(
        (bumped == 4)
            && (({ count_6() }) == 3)
            && (({
                let __idx0 = (2) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 4)
    );
    let mut plain: i32 = {
        temporary!(__tmp_7: Value<Plain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(
            temporary!(__tmp_7 = Rc::new(RefCell::new(Plain { id: 5 }))),
            id
        )
        .read()
    };
    assert!(
        (plain == 5)
            && (({ count_6() }) == 4)
            && (({
                let __idx0 = (3) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 5)
    );
    let mut inner: i32 = {
        temporary!(__tmp_8: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(
            field!(
                temporary!(__tmp_8, { make_nested_11(__tmp_8.as_pointer(), 6,) }),
                inner
            ),
            id
        )
        .read()
    };
    assert!(
        (inner == 6)
            && (({ count_6() }) == 5)
            && (({
                let __idx0 = (4) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 6)
    );
}
pub fn test_18() {
    {
        reset_5()
    };
    let mut id: i32 = {
        temporary!(__tmp_9: Value<Box<[ Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        field!(
            elem!(
                temporary!(__tmp_9, {
                    Tracked::constructor_1(__tmp_9.as_pointer().decay().offset(0), 1);
                    Tracked::constructor_1(__tmp_9.as_pointer().decay().offset(1), 2);
                })
                .decay(),
                1
            ),
            id
        )
        .read()
    };
    assert!((id == 2) && (({ count_6() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    let mut alive: bool = {
        temporary!(__tmp_10: Value<Box<[ Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        (field!(
            temporary!(__tmp_10, {
                Tracked::constructor_1(__tmp_10.as_pointer().decay().offset(0), 3);
                Tracked::constructor_1(__tmp_10.as_pointer().decay().offset(1), 4);
            })
            .decay()
            .offset((1) as isize),
            id
        )
        .read()
            == 4)
            && (({ count_6() }) == 2)
    };
    assert!((alive) && (({ count_6() }) == 4));
    assert!(
        (({
            let __idx0 = (2) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (3) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
}
pub fn sum_of_19(list: ParameterObject<CxxInitializerList<Tracked>>) -> i32 {
    let list = list.as_pointer();
    let mut sum: i32 = 0;
    {
        let __begin1: Value<Ptr<Tracked>> =
            Rc::new(RefCell::new({ (*list.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Tracked>> =
            Rc::new(RefCell::new({ (*list.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let tracked: Ptr<Tracked> = (*__begin1.borrow()).clone();
            sum += field!(tracked, id).read();
        }
    }
    return sum;
}
pub fn test_20() {
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_12: Value<Box<[ Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_11: Value<CxxInitializerList<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(
                __tmp_11 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_12, {
                        Tracked::constructor_1(__tmp_12.as_pointer().decay().offset(0), 1);
                        Tracked::constructor_1(__tmp_12.as_pointer().decay().offset(1), 2);
                    })
                    .decay(),
                    2
                )))
            );
            sum_of_19(ParameterObject::bind(__tmp_11.as_pointer()))
        }) == 3)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_6() }) == 2)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_21() {
    {
        reset_5()
    };
    assert!(4usize == 4usize);
    object!(declared, Tracked, |declared| ({
        make_9(declared.clone(), 4)
    }));
    assert!(
        ({ (*declared.borrow()).id } == 4)
            && (constructions_4.with(|rc| *rc.borrow()) == 1)
            && (({ count_6() }) == 0)
    );
}
pub fn test_22() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_13: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_13, Tracked::constructor_1(__tmp_13.as_pointer(), 1));
        }
    };
    assert!(({ count_6() }) == 1);
    {
        temporary!(__tmp_14: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14, { make_9(__tmp_14.as_pointer(), 2,) });
        }
    };
    assert!(({ count_6() }) == 2);
    {
        temporary!(__tmp_15: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        &({
            temporary!(__tmp_15, { make_9(__tmp_15.as_pointer(), 3,) });
        })
    };
    assert!(
        (({ count_6() }) == 3)
            && (({
                let __idx0 = (2) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
    {
        temporary!(__tmp_16: Value<Plain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_16 = Rc::new(RefCell::new(Plain { id: 4 })));
        }
    };
    assert!(
        (({ count_6() }) == 4)
            && (({
                let __idx0 = (3) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 4)
    );
    {
        temporary!(__tmp_17: Value<Plain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_17, { make_plain_10(__tmp_17.as_pointer(), 5,) });
        }
    };
    assert!(
        (({ count_6() }) == 5)
            && (({
                let __idx0 = (4) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 5)
    );
}
pub fn by_value_23(tracked: ParameterObject<Tracked>) -> i32 {
    let tracked = tracked.as_pointer();
    return field!(tracked, id).read();
}
pub fn test_24() {
    {
        reset_5()
    };
    {
        object!(first, Tracked::constructor_1(1));
        object!(second, Tracked, |second| ({ make_9(second.clone(), 2,) }));
        object!(converted, Tracked::constructor_1(4));
        assert!(
            (({ count_6() }) == 0)
                && ({ (*first.borrow()).id } == 1)
                && ({ (*second.borrow()).id } == 2)
        );
        assert!({ (*converted.borrow()).id } == 4);
    }
    assert!(({ count_6() }) == 3);
    {
        reset_5()
    };
    let mut id: i32 = {
        temporary!(__tmp_18: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_18, Tracked::constructor_1(__tmp_18.as_pointer(), 3));
            by_value_23(ParameterObject::bind(__tmp_18.as_pointer()))
        }
    };
    assert!((id == 3) && (({ count_6() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct p4_pointer_into_argument_temporary_Text {
    #[offset(0)]
    #[byte_size(24)]
    pub chars: CxxVector<i8>,
}
impl p4_pointer_into_argument_temporary_Text {
    pub fn constructor_1(this: Ptr<Self>, mut chars: Ptr<i8>) {
        CxxVector::construct_range(
            field_ptr!(this, chars),
            ((Rc::new(RefCell::new((chars).clone()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(chars.offset((6) as isize)))).as_pointer())
                .bind_parameter_object(),
            (),
        );
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return { ((*this.upgrade().deref()).chars).data() };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<p4_pointer_into_argument_temporary_Text>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, chars),
            ((field_ptr!(_a0, chars)).bind_rvalue(),),
        );
    }
}
pub fn data_of_25(text: LvalueRef<Const<p4_pointer_into_argument_temporary_Text>>) -> Ptr<i8> {
    let text = text.const_cast();
    return { p4_pointer_into_argument_temporary_Text::data(LvalueRef::bind((text).clone())) };
}
pub fn make_26(__return: Ptr<p4_pointer_into_argument_temporary_Text>) {
    p4_pointer_into_argument_temporary_Text::constructor_1(
        __return.clone(),
        Ptr::<i8>::from_string_literal(b"hello"),
    );
    return;
}
pub fn test_27() {
    let mut first: i8 = {
        temporary!(__tmp_19: Value<p4_pointer_into_argument_temporary_Text > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_19, { make_26(__tmp_19.as_pointer(),) });
            data_of_25(LvalueRef::bind(__tmp_19.as_pointer()))
        })
        .read()
    };
    assert!((first as i32) == (('h' as i8) as i32));
}
pub fn test_28() {
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_20: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_20, Tracked::constructor_1(__tmp_20.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_20.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    let mut sum: i32 = {
        temporary!(__tmp_21: Value<Plain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<Plain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_21 = Rc::new(RefCell::new(Plain { id: 2 })));
            plain_id_of_12(LvalueRef::bind(__tmp_21.as_pointer()))
        }) + ({
            temporary!(__tmp_22, { make_plain_10(__tmp_22.as_pointer(), 3,) });
            plain_id_of_12(LvalueRef::bind(__tmp_22.as_pointer()))
        })
    };
    assert!((sum == 5) && (({ count_6() }) == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(2)]
pub struct p4_pointer_into_conditional_temporary_Text {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    pub chars: Box<[i8]>,
}
impl p4_pointer_into_conditional_temporary_Text {
    pub fn constructor_1(this: Ptr<Self>, mut first: i8) {
        field!(this, chars).write(Box::<[_]>::from([first, 0_i8]));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return array_field_ptr!(this, chars);
    }
}
impl Destructible for p4_pointer_into_conditional_temporary_Text {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        array_elem!(this, chars, 0).write(0_i8);
    }
}
pub fn data_of_29(text: LvalueRef<Const<p4_pointer_into_conditional_temporary_Text>>) -> Ptr<i8> {
    let text = text.const_cast();
    return { p4_pointer_into_conditional_temporary_Text::data(LvalueRef::bind((text).clone())) };
}
pub fn make_30(__return: Ptr<p4_pointer_into_conditional_temporary_Text>, mut first: i8) {
    p4_pointer_into_conditional_temporary_Text::constructor_1(__return.clone(), first);
    return;
}
pub fn test_31(mut flag: bool) {
    let mut other: Ptr<i8> = Ptr::<i8>::from_string_literal(b"x");
    let mut first: i8 = {
        temporary!(__tmp_23: Value<p4_pointer_into_conditional_temporary_Text > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (if flag {
            {
                temporary!(__tmp_23, { make_30(__tmp_23.as_pointer(), 'h' as i8,) });
                data_of_29(LvalueRef::bind(__tmp_23.as_pointer()))
            }
        } else {
            (other).clone()
        })
        .read()
    };
    assert!((first as i32) == (('h' as i8) as i32));
}
pub fn test_32(mut flag: bool) {
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_24: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((if flag {
            {
                temporary!(__tmp_24, Tracked::constructor_1(__tmp_24.as_pointer(), 1));
                id_of_13(LvalueRef::bind(__tmp_24.as_pointer()))
            }
        } else {
            0
        }) == 1)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_33(mut flag: bool) {
    {
        reset_5()
    };
    let mut taken: bool = {
        temporary!(__tmp_25: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (flag)
            && (({
                temporary!(__tmp_25, Tracked::constructor_1(__tmp_25.as_pointer(), 1));
                id_of_13(LvalueRef::bind(__tmp_25.as_pointer()))
            }) == 1)
    };
    assert!((!(taken)) && (({ count_6() }) == 0));
    let mut seen: i32 = {
        temporary!(__tmp_26: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if flag {
            {
                temporary!(__tmp_26, Tracked::constructor_1(__tmp_26.as_pointer(), 2));
                id_of_13(LvalueRef::bind(__tmp_26.as_pointer()))
            }
        } else {
            {
                temporary!(__tmp_27, Tracked::constructor_1(__tmp_27.as_pointer(), 3));
                id_of_13(LvalueRef::bind(__tmp_27.as_pointer()))
            }
        }
    };
    assert!(
        (seen == 3)
            && (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
    let mut skipped: bool = {
        temporary!(__tmp_28: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!(flag))
            || (({
                temporary!(__tmp_28, Tracked::constructor_1(__tmp_28.as_pointer(), 4));
                id_of_13(LvalueRef::bind(__tmp_28.as_pointer()))
            }) == 4)
    };
    assert!((skipped) && (({ count_6() }) == 1) && (constructions_4.with(|rc| *rc.borrow()) == 1));
}
pub fn test_34() {
    {
        reset_5()
    };
    let mut seen: i32 = {
        temporary!(__tmp_29: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            &({
                temporary!(__tmp_29, Tracked::constructor_1(__tmp_29.as_pointer(), 1));
                id_of_13(LvalueRef::bind(__tmp_29.as_pointer()))
            });
            { count_6() }
        }
    };
    assert!((seen == 0) && (({ count_6() }) == 1));
}
pub fn test_35() {
    {
        reset_5()
    };
    let mut iterations: i32 = 0;
    'loop_: while {
        temporary!(__tmp_30: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_30,
                Tracked::constructor_1(__tmp_30.as_pointer(), iterations)
            );
            id_of_13(LvalueRef::bind(__tmp_30.as_pointer()))
        }) < 3
    } {
        assert!(({ count_6() }) == (iterations + 1));
        iterations.prefix_inc();
    }
    assert!((iterations == 3) && (({ count_6() }) == 4));
}
pub fn test_36() {
    {
        reset_5()
    };
    let mut id: i32 = {
        temporary!(__tmp_31: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_31, Tracked::constructor_1(__tmp_31.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_31.as_pointer()))
        }
    };
    let mut seen: i32 = { count_6() };
    assert!((id == 1) && (seen == 1));
}
pub fn test_37() {
    {
        reset_5()
    };
    if {
        temporary!(__tmp_32: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_32, Tracked::constructor_1(__tmp_32.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_32.as_pointer()))
        }) == 1
    } {
        assert!(({ count_6() }) == 1);
    } else {
        assert!(false);
    }
}
pub fn test_38() {
    {
        reset_5()
    };
    {
        let mut i: i32 = {
            temporary!(__tmp_33: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_33, Tracked::constructor_1(__tmp_33.as_pointer(), 0));
                id_of_13(LvalueRef::bind(__tmp_33.as_pointer()))
            }
        };
        'loop_: while {
            temporary!(__tmp_34: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            i < ({
                temporary!(__tmp_34, Tracked::constructor_1(__tmp_34.as_pointer(), 2));
                id_of_13(LvalueRef::bind(__tmp_34.as_pointer()))
            })
        } {
            'for_body: {
                assert!(({ count_6() }) == ((2 * i) + 2));
            }
            {
                temporary!(__tmp_35: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                i += {
                    temporary!(__tmp_35, Tracked::constructor_1(__tmp_35.as_pointer(), 1));
                    id_of_13(LvalueRef::bind(__tmp_35.as_pointer()))
                }
            };
        }
    }
    assert!(({ count_6() }) == 6);
}
pub fn alive_in_return_39() -> bool {
    return {
        temporary!(__tmp_36: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_36, Tracked::constructor_1(__tmp_36.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_36.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    };
}
pub fn test_40() {
    {
        reset_5()
    };
    assert!({ alive_in_return_39() });
    assert!(({ count_6() }) == 1);
}
pub fn seen_by_41(tracked: LvalueRef<Const<Tracked>>) -> i32 {
    let tracked = tracked.const_cast();
    return { count_6() };
}
pub fn test_42() {
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_37: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_37, Tracked::constructor_1(__tmp_37.as_pointer(), 1));
            seen_by_41(LvalueRef::bind(__tmp_37.as_pointer()))
        }) == 0)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(({ count_6() }) == 1);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p4_mem_initializer_Wrapper {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub seen: i32,
}
impl p4_mem_initializer_Wrapper {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_mem_initializer_Wrapper {
    fn default() -> Self {
        {
            p4_mem_initializer_Wrapper {
                id: {
                    temporary!(__tmp_38: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_38, Tracked::constructor_1(__tmp_38.as_pointer(), 1));
                        id_of_13(LvalueRef::bind(__tmp_38.as_pointer()))
                    }
                },
                seen: ({ count_6() }),
            }
        }
    }
}
pub fn test_43() {
    {
        reset_5()
    };
    let mut wrapper: p4_mem_initializer_Wrapper = <p4_mem_initializer_Wrapper>::default();
    assert!((wrapper.id == 1) && (wrapper.seen == 1));
}
pub fn test_44() {
    {
        reset_5()
    };
    switch!(match {
        temporary!(__tmp_39: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_39, Tracked::constructor_1(__tmp_39.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_39.as_pointer()))
        }
    } {
        __v if __v == 1 => {
            assert!(({ count_6() }) == 1);
            break;
        }
        _ => {
            assert!(false);
        }
    });
    {
        let mut id: i32 = {
            temporary!(__tmp_40: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_40, Tracked::constructor_1(__tmp_40.as_pointer(), 2));
                id_of_13(LvalueRef::bind(__tmp_40.as_pointer()))
            }
        };
        if id != 0 {
            assert!((id == 2) && (({ count_6() }) == 2));
        }
    }
    {
        let mut id: i32 = {
            temporary!(__tmp_41: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_41, Tracked::constructor_1(__tmp_41.as_pointer(), 3));
                id_of_13(LvalueRef::bind(__tmp_41.as_pointer()))
            }
        };
        if id == 3 {
            assert!(({ count_6() }) == 3);
        }
    }
    let mut iterations: i32 = 0;
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            temporary!(__tmp_42: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_42,
                    Tracked::constructor_1(__tmp_42.as_pointer(), iterations)
                );
                id_of_13(LvalueRef::bind(__tmp_42.as_pointer()))
            }) < 2
        })
    {
        __do_while = false;
        iterations.prefix_inc();
    }
    assert!((iterations == 2) && (({ count_6() }) == 5));
}
pub fn test_45() {
    let round: Value<i32> = Rc::new(RefCell::new(0_i32));
    let alive: Value<bool> = Rc::new(RefCell::new(false));
    goto_block!({
        '__entry: {
            {
                reset_5()
            };
            *round.borrow_mut() = 0;
        }
        'again: {
            *alive.borrow_mut() = {
                temporary!(__tmp_43: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                (({
                    temporary!(
                        __tmp_43,
                        Tracked::constructor_1(__tmp_43.as_pointer(), { *round.borrow() })
                    );
                    id_of_13(LvalueRef::bind(__tmp_43.as_pointer()))
                }) == (*round.borrow()))
                    && (({ count_6() }) == (*round.borrow()))
            };
            assert!({ *alive.borrow() });
            if (*(*round.borrow_mut()).prefix_inc()) < 2 {
                goto!('again);
            }
            assert!(({ count_6() }) == 2);
        }
    });
}
pub fn test_46() {
    {
        reset_5()
    };
    let mut values: [i32; 2] = {
        temporary!(__tmp_44: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        [
            {
                temporary!(__tmp_44, Tracked::constructor_1(__tmp_44.as_pointer(), 1));
                id_of_13(LvalueRef::bind(__tmp_44.as_pointer()))
            },
            { count_6() },
        ]
    };
    assert!((values[(0) as usize] == 1) && (values[(1) as usize] == 0) && (({ count_6() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p4_default_member_initializer_of_constructor_Defaults {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub seen: i32,
}
impl p4_default_member_initializer_of_constructor_Defaults {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_default_member_initializer_of_constructor_Defaults {
    fn default() -> Self {
        {
            p4_default_member_initializer_of_constructor_Defaults {
                id: {
                    temporary!(__tmp_45: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_45, Tracked::constructor_1(__tmp_45.as_pointer(), 1));
                        id_of_13(LvalueRef::bind(__tmp_45.as_pointer()))
                    }
                },
                seen: ({ count_6() }),
            }
        }
    }
}
pub fn test_47() {
    {
        reset_5()
    };
    let mut defaults: p4_default_member_initializer_of_constructor_Defaults =
        <p4_default_member_initializer_of_constructor_Defaults>::default();
    assert!((defaults.id == 1) && (defaults.seen == 1) && (({ count_6() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p4_array_initializer_default_arguments_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p4_array_initializer_default_arguments_Element {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.const_cast();
        field!(this, seen).write({ count_6() });
    }
}
pub fn test_48() {
    {
        reset_5()
    };
    let elements: Value<Box<[p4_array_initializer_default_arguments_Element]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        temporary!(__tmp_46: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            p4_array_initializer_default_arguments_Element::constructor_1(
                elements.as_pointer().decay().offset(0),
                LvalueRef::bind(temporary!(
                    __tmp_46,
                    Tracked::constructor_1(__tmp_46.as_pointer(), 1)
                )),
            );
            p4_array_initializer_default_arguments_Element::constructor_1(
                elements.as_pointer().decay().offset(1),
                LvalueRef::bind(temporary!(
                    __tmp_47,
                    Tracked::constructor_1(__tmp_47.as_pointer(), 1)
                )),
            );
        }
    };
    assert!(
        ({ (*elements.borrow())[(0) as usize].seen } == 0)
            && ({ (*elements.borrow())[(1) as usize].seen } == 0)
            && (({ count_6() }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p4_constructor_argument_Wrapper {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub seen: i32,
}
impl p4_constructor_argument_Wrapper {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.const_cast();
        field!(this, id).write(field!(tracked, id).read());
        field!(this, seen).write({ count_6() });
    }
}
pub fn test_49() {
    {
        reset_5()
    };
    object!(direct, p4_constructor_argument_Wrapper, |direct| {
        temporary!(__tmp_48: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        p4_constructor_argument_Wrapper::constructor_1(
            direct.clone(),
            LvalueRef::bind(temporary!(
                __tmp_48,
                Tracked::constructor_1(__tmp_48.as_pointer(), 1)
            )),
        )
    });
    assert!(
        ({ (*direct.borrow()).id } == 1)
            && ({ (*direct.borrow()).seen } == 0)
            && (({ count_6() }) == 1)
    );
    object!(copied, p4_constructor_argument_Wrapper, |copied| {
        temporary!(__tmp_49: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        p4_constructor_argument_Wrapper::constructor_1(
            copied.clone(),
            LvalueRef::bind(temporary!(
                __tmp_49,
                Tracked::constructor_1(__tmp_49.as_pointer(), 2)
            )),
        )
    });
    assert!(
        ({ (*copied.borrow()).id } == 2)
            && ({ (*copied.borrow()).seen } == 1)
            && (({ count_6() }) == 2)
    );
}
pub fn test_50() {
    {
        reset_5()
    };
    let run: Value<FnPtr<fn() -> bool>> = Rc::new(RefCell::new(FnPtr::<fn() -> bool>::new(
        || -> bool {
            {
                return {
                    temporary!(__tmp_50: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (({
                        temporary!(__tmp_50, Tracked::constructor_1(__tmp_50.as_pointer(), 1));
                        id_of_13(LvalueRef::bind(__tmp_50.as_pointer()))
                    }) == 1)
                        && (({ count_6() }) == 0)
                };
            }
        },
    )));
    let mut inner: bool = ({ (*run.borrow()).call() }) && (({ count_6() }) == 1);
    assert!(inner);
}
pub fn test_51() {
    {
        reset_5()
    };
    let id: Value<FnPtr<fn(LvalueRef<Const<Tracked>>) -> i32>> = Rc::new(RefCell::new(FnPtr::<
        fn(LvalueRef<Const<Tracked>>) -> i32,
    >::new(
        |tracked: LvalueRef<Const<Tracked>>| -> i32 {
            {
                let tracked = tracked.const_cast();
                return field!(tracked, id).read();
            }
        },
    )));
    let mut alive: bool = {
        temporary!(__tmp_51: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_51, Tracked::constructor_1(__tmp_51.as_pointer(), 1));
            (*id.borrow()).call(LvalueRef::bind(__tmp_51.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(({ count_6() }) == 1);
}
pub fn test_52() {
    {
        reset_5()
    };
    let mut sum: i32 = {
        temporary!(__tmp_52: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_52, Tracked::constructor_1(__tmp_52.as_pointer(), 1));
            temporary!(__tmp_53, Tracked::constructor_1(__tmp_53.as_pointer(), 2));
            operator_add_8(
                LvalueRef::bind(__tmp_52.as_pointer()),
                LvalueRef::bind(__tmp_53.as_pointer()),
            )
        }
    };
    assert!((sum == 3) && (({ count_6() }) == 2));
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_54: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (field!(
            (libcc2rs::max(
                (temporary!(__tmp_54, Tracked::constructor_1(__tmp_54.as_pointer(), 1)))
                    .bind_lvalue_const(),
                (temporary!(__tmp_55, Tracked::constructor_1(__tmp_55.as_pointer(), 2)))
                    .bind_lvalue_const()
            ))
            .const_cast(),
            id
        )
        .read()
            == 2)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(({ count_6() }) == 2);
    {
        reset_5()
    };
    {
        object!(mut values, CxxVector<Tracked>, |values| {
            CxxVector::construct(values, ())
        });
        CxxVector::reserve(&mut values, 1_usize);
        {
            temporary!(__tmp_56: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                &mut values,
                (temporary!(__tmp_56, Tracked::constructor_1(__tmp_56.as_pointer(), 3)))
                    .bind_rvalue(),
            )
        };
        assert!((({ count_6() }) == 1) && (field!((values).element(0_usize), id).read() == 3));
        object!(mut numbers, CxxVector<i32>, |numbers| CxxVector::construct(
            numbers,
            ()
        ));
        CxxVector::push_back(&mut numbers, 5);
        assert!(((numbers).element(0_usize).read()) == 5);
    }
    assert!(({ count_6() }) == 2);
}
pub fn test_53(mut flag: bool) {
    {
        reset_5()
    };
    let mut late: bool = {
        temporary!(__tmp_57: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (constructions_4.with(|rc| *rc.borrow()) == 0)
            && (({
                temporary!(__tmp_57, Tracked::constructor_1(__tmp_57.as_pointer(), 1));
                id_of_13(LvalueRef::bind(__tmp_57.as_pointer()))
            }) == 1)
            && (constructions_4.with(|rc| *rc.borrow()) == 1)
    };
    assert!(late);
    let mut seen: i32 = {
        temporary!(__tmp_58: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if flag {
            {
                temporary!(__tmp_58, Tracked::constructor_1(__tmp_58.as_pointer(), 2));
                id_of_13(LvalueRef::bind(__tmp_58.as_pointer()))
            }
        } else {
            constructions_4.with(|rc| *rc.borrow())
        }
    };
    assert!(
        (seen == 1) && (constructions_4.with(|rc| *rc.borrow()) == 1) && (({ count_6() }) == 1)
    );
}
pub fn test_54(mut flag: bool) {
    {
        reset_5()
    };
    let mut id: i32 = {
        temporary!(__tmp_59: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(
            temporary!(
                __tmp_59,
                if flag {
                    {
                        make_9(__tmp_59.as_pointer(), 1)
                    };
                } else {
                    {
                        make_9(__tmp_59.as_pointer(), 2)
                    };
                }
            ),
            id
        )
        .read()
    };
    assert!(
        (id == 1)
            && (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    let mut plain: i32 = {
        temporary!(__tmp_60: Value<Plain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(
            temporary!(
                __tmp_60,
                if flag {
                    {
                        make_plain_10(__tmp_60.as_pointer(), 3)
                    };
                } else {
                    (__tmp_60.as_pointer()).write(Plain { id: 4 });
                }
            ),
            id
        )
        .read()
    };
    assert!(
        (plain == 3)
            && (({ count_6() }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p4_member_function_and_pointer_arguments_Receiver {}
impl p4_member_function_and_pointer_arguments_Receiver {
    pub fn id_of(this: LvalueRef<Const<Self>>, tracked: LvalueRef<Const<Tracked>>) -> i32 {
        let this = this.const_cast();
        let tracked = tracked.const_cast();
        return field!(tracked, id).read();
    }
}
pub fn test_55() {
    {
        reset_5()
    };
    let receiver: Value<p4_member_function_and_pointer_arguments_Receiver> = Rc::new(RefCell::new(
        <p4_member_function_and_pointer_arguments_Receiver>::default(),
    ));
    let mut alive: bool = {
        temporary!(__tmp_61: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            let __object = receiver.as_pointer();
            temporary!(__tmp_61, Tracked::constructor_1(__tmp_61.as_pointer(), 1));
            p4_member_function_and_pointer_arguments_Receiver::id_of(
                LvalueRef::bind(__object),
                LvalueRef::bind(__tmp_61.as_pointer()),
            )
        }) == 1)
            && (({ count_6() }) == 0)
    };
    assert!((alive) && (({ count_6() }) == 1));
    let mut pointer: FnPtr<fn(LvalueRef<Const<Tracked>>) -> i32> =
        FnPtr::<fn(LvalueRef<Const<Tracked>>) -> i32>::new(id_of_13);
    {
        temporary!(__tmp_62: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        alive = (({
            let __callee = (pointer).clone();
            temporary!(__tmp_62, Tracked::constructor_1(__tmp_62.as_pointer(), 2));
            __callee.call(LvalueRef::bind(__tmp_62.as_pointer()))
        }) == 2)
            && (({ count_6() }) == 1)
    };
    assert!((alive) && (({ count_6() }) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p4_new_expression_argument_Wrapper {
    #[offset(0)]
    pub seen: i32,
}
impl p4_new_expression_argument_Wrapper {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.const_cast();
        field!(this, seen).write({ count_6() });
    }
}
pub fn test_56() {
    {
        reset_5()
    };
    let mut wrapper: Ptr<p4_new_expression_argument_Wrapper> = {
        temporary!(__tmp_63: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p =
                Ptr::alloc(<p4_new_expression_argument_Wrapper as ZeroInitialization>::zero_init());
            p4_new_expression_argument_Wrapper::constructor_1(
                __p.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_63,
                    Tracked::constructor_1(__tmp_63.as_pointer(), 1)
                )),
            );
            __p
        }
    };
    assert!((field!(wrapper, seen).read() == 0) && (({ count_6() }) == 1));
    wrapper.delete();
}
pub fn once_57() -> bool {
    let _ = alive_58.with(|_| ());
    return alive_58.with(|rc| *rc.borrow());
}
pub fn test_59() {
    {
        reset_5()
    };
    assert!(({ once_57() }) && (({ count_6() }) == 1));
    assert!(
        ({ once_57() }) && (({ count_6() }) == 1) && (constructions_4.with(|rc| *rc.borrow()) == 1)
    );
}
thread_local!(
    static alive_58: Value<bool> = Rc::new(RefCell::new({
        temporary!(__tmp_64: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_64, Tracked::constructor_1(__tmp_64.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_64.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    }));
);
thread_local!(
    pub static alive_60: Value<bool> = Rc::new(RefCell::new({
        temporary!(__tmp_65: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_65, Tracked::constructor_1(__tmp_65.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_65.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    }));
);
thread_local!(
    pub static seen_61: Value<i32> = Rc::new(RefCell::new({ count_6() }));
);
pub fn test_62() {
    assert!((alive_60.with(|rc| *rc.borrow())) && (seen_61.with(|rc| *rc.borrow()) == 1));
}
pub fn test_63() {
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_67: Value<Source > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_66, {
                Source::to_Tracked(
                    LvalueRef::bind(temporary!(
                        __tmp_67 = Rc::new(RefCell::new(Source { id: 1 }))
                    )),
                    __tmp_66.as_pointer(),
                )
            });
            id_of_13(LvalueRef::bind(__tmp_66.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    };
    assert!((alive) && (({ count_6() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 1)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == -1_i32)
    );
    {
        temporary!(__tmp_68: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        alive = (({
            temporary!(__tmp_68, Tracked::constructor_1(__tmp_68.as_pointer(), 2));
            id_of_13(LvalueRef::bind(__tmp_68.as_pointer()))
        }) == 2)
            && (({ count_6() }) == 2)
    };
    assert!(
        (alive)
            && (({ count_6() }) == 3)
            && (({
                let __idx0 = (2) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
}
pub fn test_64() {
    {
        reset_5()
    };
    object!(target, Tracked::constructor_1(0));
    {
        temporary!(__tmp_69: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_69, { make_9(__tmp_69.as_pointer(), 1,) });
            assign!(target = __tmp_69)
        }
    };
    assert!(
        ({ (*target.borrow()).id } == 1)
            && (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    {
        temporary!(__tmp_70: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_70, Tracked::constructor_1(__tmp_70.as_pointer(), 2));
            assign!(target = __tmp_70)
        }
    };
    assert!(
        ({ (*target.borrow()).id } == 2)
            && (({ count_6() }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p4_return_order_Snapshot {
    #[offset(0)]
    pub seen: i32,
}
impl p4_return_order_Snapshot {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.const_cast();
        field!(this, seen).write({ count_6() });
    }
}
pub fn build_65() -> p4_return_order_Snapshot {
    object!(local, Tracked::constructor_1(1));
    return {
        temporary!(__tmp_71: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<p4_return_order_Snapshot> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p4_return_order_Snapshot::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_71,
                    Tracked::constructor_1(__tmp_71.as_pointer(), 2)
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn test_66() {
    {
        reset_5()
    };
    let mut snapshot: p4_return_order_Snapshot = { build_65() };
    assert!((snapshot.seen == 0) && (({ count_6() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct p4_contextual_conversion_Truthy {
    #[offset(0)]
    #[byte_size(4)]
    pub tracked: Tracked,
}
impl p4_contextual_conversion_Truthy {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ count_6() }) == 0;
    }
}
pub fn test_67() {
    {
        reset_5()
    };
    if {
        temporary!(__tmp_72: Value<p4_contextual_conversion_Truthy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            p4_contextual_conversion_Truthy::to_bool(LvalueRef::bind(temporary!(__tmp_72, {
                Tracked::constructor_1(field_ptr!(__tmp_72.as_pointer(), tracked), 1);
            })))
        }
    } {
        assert!(({ count_6() }) == 1);
    } else {
        assert!(false);
    }
}
pub fn test_68() {
    {
        reset_5()
    };
    let mut id: i32 = {
        temporary!(__tmp_73: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ({
                (*temporary!(
                    __tmp_73 = Rc::new(RefCell::new(lambda!(
                        {
                            let tracked: Value<Tracked> = Rc::new(RefCell::new({
                                let __v: Value<Tracked> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Tracked::constructor_1(__v.as_pointer(), 1);
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }));
                        },
                        || -> i32 {
                            return { (*tracked.borrow()).id };
                        }
                    )))
                )
                .upgrade()
                .deref())
                .clone()
            })
            .call()
        }
    };
    assert!((id == 1) && (({ count_6() }) == 1));
    let mut alive: bool = {
        temporary!(__tmp_74: Value<FnPtr<fn() -> bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            ({
                (*temporary!(
                    __tmp_74 = Rc::new(RefCell::new(lambda!(
                        {
                            let tracked: Value<Tracked> = Rc::new(RefCell::new({
                                let __v: Value<Tracked> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Tracked::constructor_1(__v.as_pointer(), 2);
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }));
                        },
                        || -> bool {
                            return ({ count_6() }) == 1;
                        }
                    )))
                )
                .upgrade()
                .deref())
                .clone()
            })
            .call()
        }) && (({ count_6() }) == 1)
    };
    assert!(
        (alive)
            && (({ count_6() }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p5_default_argument_of_array_element_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p5_default_argument_of_array_element_Element {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.const_cast();
        field!(this, seen).write({ count_6() });
    }
}
pub fn test_69() {
    {
        reset_5()
    };
    let elements: Value<Box<[p5_default_argument_of_array_element_Element]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        temporary!(__tmp_76: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        for __tmp_75 in 0..2 {
            p5_default_argument_of_array_element_Element::constructor_1(
                elements.as_pointer().decay().offset(__tmp_75),
                LvalueRef::bind(temporary!(
                    __tmp_76,
                    Tracked::constructor_1(__tmp_76.as_pointer(), 1)
                )),
            );
        }
    };
    assert!(
        ({ (*elements.borrow())[(0) as usize].seen } == 0)
            && ({ (*elements.borrow())[(1) as usize].seen } == 1)
            && (({ count_6() }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p5_default_argument_of_new_array_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p5_default_argument_of_new_array_Element {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.const_cast();
        field!(this, seen).write({ count_6() });
    }
}
pub fn test_70() {
    {
        reset_5()
    };
    let mut elements: Ptr<p5_default_argument_of_new_array_Element> = {
        let __n = (2_usize) as usize;
        let __p = Ptr::alloc_array(
            (0..__n)
                .map(|_| {
                    <p5_default_argument_of_new_array_Element as ZeroInitialization>::zero_init()
                })
                .collect::<Box<[p5_default_argument_of_new_array_Element]>>(),
        );
        for __i in 0..__n {
            {
                temporary!(__tmp_77: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                p5_default_argument_of_new_array_Element::constructor_1(
                    __p.offset(__i),
                    LvalueRef::bind(temporary!(
                        __tmp_77,
                        Tracked::constructor_1(__tmp_77.as_pointer(), 1)
                    )),
                )
            };
        }
        __p
    };
    assert!(
        (field!(elem!(elements, 0), seen).read() == 0)
            && (field!(elem!(elements, 1), seen).read() == 1)
            && (({ count_6() }) == 2)
    );
    elements.delete();
}
pub fn test_71() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_78: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let bound: Ptr<Tracked> =
            temporary!(__tmp_78, Tracked::constructor_1(__tmp_78.as_pointer(), 1));
        assert!((({ count_6() }) == 0) && (field!(bound, id).read() == 1));
    }
    assert!(
        (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_72() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_79: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let constant: Ptr<Tracked> =
            temporary!(__tmp_79, Tracked::constructor_1(__tmp_79.as_pointer(), 1));
        temporary!(__tmp_80: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let dynamic: Ptr<Tracked> =
            temporary!(__tmp_80, Tracked::constructor_1(__tmp_80.as_pointer(), 2));
        temporary!(__tmp_81: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let reinterpreted: Ptr<Tracked> =
            temporary!(__tmp_81, Tracked::constructor_1(__tmp_81.as_pointer(), 3));
        temporary!(__tmp_82: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let explicit_conversion: Ptr<Tracked> =
            temporary!(__tmp_82, Tracked::constructor_1(__tmp_82.as_pointer(), 4));
        assert!(({ count_6() }) == 0);
        assert!((field!(constant, id).read() == 1) && (field!(dynamic, id).read() == 2));
        assert!(
            (field!(reinterpreted, id).read() == 3)
                && (field!(explicit_conversion, id).read() == 4)
        );
    }
    assert!(({ count_6() }) == 4);
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
    assert!(
        (({
            let __idx0 = (2) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (3) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_73() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_83: Value<Box<[ Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        let list: Value<CxxInitializerList<Tracked>> =
            Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_83, {
                    Tracked::constructor_1(__tmp_83.as_pointer().decay().offset(0), 1);
                    Tracked::constructor_1(__tmp_83.as_pointer().decay().offset(1), 2);
                })
                .decay(),
                2,
            )));
        assert!({ (({ count_6() }) == 0) && ((*list.borrow()).size() == 2_usize) });
    }
    assert!(
        (({ count_6() }) == 2)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_74() {
    {
        reset_5()
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 2 {
            'for_body: {
                temporary!(__tmp_84: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let bound: Ptr<Tracked> =
                    temporary!(__tmp_84, Tracked::constructor_1(__tmp_84.as_pointer(), i));
                assert!((({ count_6() }) == i) && ({ field!(bound, id).read() } == { i }));
            }
            i.prefix_inc();
        }
    }
    assert!(({ count_6() }) == 2);
}
pub fn leave_early_75() -> i32 {
    temporary!(__tmp_85: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let bound: Ptr<Tracked> =
        temporary!(__tmp_85, Tracked::constructor_1(__tmp_85.as_pointer(), 2));
    if field!(bound, id).read() == 2 {
        return { count_6() };
    }
    return -1_i32;
}
pub fn test_76() {
    goto_block!({
        '__entry: {
            {
                reset_5()
            };
            'loop_: while true {
                temporary!(__tmp_86: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let bound: Ptr<Tracked> =
                    temporary!(__tmp_86, Tracked::constructor_1(__tmp_86.as_pointer(), 1));
                if field!(bound, id).read() == 1 {
                    break;
                };
            }
            assert!(({ count_6() }) == 1);
            assert!((({ leave_early_75() }) == 1) && (({ count_6() }) == 2));
            {
                temporary!(__tmp_87: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let bound: Ptr<Tracked> =
                    temporary!(__tmp_87, Tracked::constructor_1(__tmp_87.as_pointer(), 3));
                if field!(bound, id).read() == 3 {
                    goto!('out);
                }
            }
        }
        'out: {
            assert!(
                (({ count_6() }) == 3)
                    && (({
                        let __idx0 = (2) as usize;
                        destroyed_2.with(|rc| rc.borrow()[__idx0])
                    }) == 3)
            );
        }
    });
}
pub fn test_77() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_88: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let bound: Ptr<Tracked> =
            temporary!(__tmp_88, Tracked::constructor_1(__tmp_88.as_pointer(), 1));
        if field!(bound, id).read() == 1 {
            assert!(({ count_6() }) == 0);
        }
    }
    assert!(({ count_6() }) == 1);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p6_1_converted_initializer_Bits {
    #[offset(0)]
    #[bits(0, 4)]
    pub field: i32,
}
pub fn test_78() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_89: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let converted: Ptr<Tracked> = {
            temporary!(__tmp_90: Value<Source > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_89, {
                Source::to_Tracked(
                    LvalueRef::bind(temporary!(
                        __tmp_90 = Rc::new(RefCell::new(Source { id: 1 }))
                    )),
                    __tmp_89.as_pointer(),
                )
            })
        };
        assert!(
            (({ count_6() }) == 1)
                && (({
                    let __idx0 = (0) as usize;
                    destroyed_2.with(|rc| rc.borrow()[__idx0])
                }) == -1_i32)
                && (field!(converted, id).read() == 1)
        );
        temporary!(__tmp_91: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let constructed: Ptr<Tracked> =
            temporary!(__tmp_91, Tracked::constructor_1(__tmp_91.as_pointer(), 2));
        temporary!(__tmp_92: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let listed: Ptr<Tracked> =
            temporary!(__tmp_92, Tracked::constructor_1(__tmp_92.as_pointer(), 3));
        temporary!(__tmp_93: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let widened: Ptr<f64> = temporary!(__tmp_93 = Rc::new(RefCell::new(4_f64)));
        let mut narrow: i32 = 5;
        temporary!(__tmp_94: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let copied: Ptr<i64> = temporary!(__tmp_94 = Rc::new(RefCell::new(narrow as i64)));
        narrow = 6;
        let mut bits: p6_1_converted_initializer_Bits =
            p6_1_converted_initializer_Bits { field: 7 };
        temporary!(__tmp_95: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let field: Ptr<i32> = temporary!(__tmp_95 = Rc::new(RefCell::new(bits.field)));
        bits.field = 1;
        assert!(
            (({ count_6() }) == 1)
                && (field!(constructed, id).read() == 2)
                && (field!(listed, id).read() == 3)
        );
        assert!(((widened.read()) == 4_f64) && ((copied.read()) == 5_i64) && ((field.read()) == 7));
    }
    assert!(({ count_6() }) == 4);
    assert!(
        (({
            let __idx0 = (1) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 3)
            && (({
                let __idx0 = (2) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
            && (({
                let __idx0 = (3) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_79() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_96: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __decomp_80: Ptr<Tracked> = temporary!(__tmp_96, { make_9(__tmp_96.as_pointer(), 1,) });
        object!(__decomp_81, Tracked, |__decomp_81| ({
            make_9(__decomp_81.clone(), 2)
        }));
        assert!(
            (({ count_6() }) == 0)
                && (field!(__decomp_80, id).read() == 1)
                && ({ (*__decomp_81.borrow()).id } == 2)
        );
    }
    assert!(
        (({ count_6() }) == 2)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_82() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_97: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let id: Ptr<i32> = field_ptr!(
            temporary!(__tmp_97, Tracked::constructor_1(__tmp_97.as_pointer(), 1)),
            id
        );
        assert!((({ count_6() }) == 0) && ((id.read()) == 1));
    }
    assert!(
        (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_83(mut flag: bool) {
    {
        reset_5()
    };
    {
        temporary!(__tmp_98: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let parenthesized: Ptr<Tracked> =
            temporary!(__tmp_98, Tracked::constructor_1(__tmp_98.as_pointer(), 1));
        temporary!(__tmp_99: Value<Box<[ Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        let element: Ptr<Tracked> = temporary!(__tmp_99, {
            Tracked::constructor_1(__tmp_99.as_pointer().decay().offset(0), 2);
            Tracked::constructor_1(__tmp_99.as_pointer().decay().offset(1), 3);
        })
        .decay()
        .offset((0) as isize);
        temporary!(__tmp_100: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let member: Ptr<i32> =
            (temporary!(__tmp_100, Tracked::constructor_1(__tmp_100.as_pointer(), 4)))
                .member::<i32>(DataMemberPointer::from_offset(
                    offset_of_field!(Tracked, id) as isize,
                ));
        temporary!(__tmp_101: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let cast: Ptr<Tracked> =
            temporary!(__tmp_101, Tracked::constructor_1(__tmp_101.as_pointer(), 5));
        temporary!(__tmp_102: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let chosen: Ptr<Tracked> = if flag {
            temporary!(__tmp_102, Tracked::constructor_1(__tmp_102.as_pointer(), 6))
        } else {
            temporary!(__tmp_103, Tracked::constructor_1(__tmp_103.as_pointer(), 7))
        };
        temporary!(__tmp_104: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let last: Ptr<Tracked> = {
            0;
            temporary!(__tmp_104, Tracked::constructor_1(__tmp_104.as_pointer(), 8))
        };
        assert!(({ count_6() }) == 0);
        assert!(
            (field!(parenthesized, id).read() == 1)
                && (field!(element, id).read() == 2)
                && ((member.read()) == 4)
        );
        assert!(
            (field!(cast, id).read() == 5)
                && (field!(chosen, id).read() == 6)
                && (field!(last, id).read() == 8)
        );
    }
    assert!(({ count_6() }) == 7);
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 8)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 6)
            && (({
                let __idx0 = (2) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 5)
    );
    assert!(
        (({
            let __idx0 = (3) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (4) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 3)
            && (({
                let __idx0 = (5) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
    assert!(
        ({
            let __idx0 = (6) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 1
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_recursive_extension_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub tracked: Ptr<Tracked>,
}
pub fn test_84() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_106: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<p6_recursive_extension_Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let holder: Ptr<p6_recursive_extension_Holder> = temporary!(
            __tmp_105 = Rc::new(RefCell::new(p6_recursive_extension_Holder {
                tracked: temporary!(__tmp_106, Tracked::constructor_1(__tmp_106.as_pointer(), 1)),
            }))
        );
        assert!(
            (({ count_6() }) == 0) && (field!(field!(holder, tracked).cloned(), id).read() == 1)
        );
    }
    assert!(({ count_6() }) == 1);
}
pub fn test_85() {
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_107: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (field!(
            ({
                temporary!(__tmp_107, Tracked::constructor_1(__tmp_107.as_pointer(), 1));
                identity_14(LvalueRef::bind(__tmp_107.as_pointer()))
            })
            .const_cast(),
            id
        )
        .read()
            == 1)
            && (({ count_6() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn take_86(tracked: RvalueRef<Tracked>) -> i32 {
    let tracked = tracked.as_pointer();
    return field!(tracked, id).read();
}
pub fn test_87() {
    {
        reset_5()
    };
    let mut alive: bool = {
        temporary!(__tmp_108: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_108, Tracked::constructor_1(__tmp_108.as_pointer(), 1));
            take_86(RvalueRef::bind(__tmp_108.as_pointer()))
        }) == 1)
            && (({ count_6() }) == 0)
    };
    assert!((alive) && (({ count_6() }) == 1));
    {
        temporary!(__tmp_109: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        alive = (({
            take_86(RvalueRef::bind(temporary!(
                __tmp_109,
                Tracked::constructor_1(__tmp_109.as_pointer(), 2)
            )))
        }) == 2)
            && (({ count_6() }) == 1)
    };
    assert!((alive) && (({ count_6() }) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_10_parenthesized_aggregate_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub tracked: Ptr<Tracked>,
}
pub fn test_88() {
    {
        reset_5()
    };
    {
        temporary!(__tmp_110: Value<p6_10_parenthesized_aggregate_Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let holder: Ptr<p6_10_parenthesized_aggregate_Holder> = {
            temporary!(__tmp_111: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(
                __tmp_110 = Rc::new(RefCell::new(p6_10_parenthesized_aggregate_Holder {
                    tracked: temporary!(
                        __tmp_111,
                        Tracked::constructor_1(__tmp_111.as_pointer(), 1)
                    ),
                }))
            )
        };
        assert!(({ count_6() }) == 1);
    }
    assert!(({ count_6() }) == 1);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct p6_12_new_initializer_Holder {
    #[offset(0)]
    pub id: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub tracked: Ptr<Tracked>,
}
pub fn test_89() {
    {
        reset_5()
    };
    let mut holder: Ptr<p6_12_new_initializer_Holder> = {
        temporary!(__tmp_112: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Ptr::alloc(p6_12_new_initializer_Holder {
            id: 1,
            tracked: temporary!(__tmp_112, Tracked::constructor_1(__tmp_112.as_pointer(), 2)),
        })
    };
    assert!((({ count_6() }) == 1) && (field!(holder, id).read() == 1));
    holder.delete();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct p7_range_initializer_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub tracked: Tracked,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub values: Box<[i32]>,
}
impl p7_range_initializer_Holder {
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<p7_range_initializer_Holder>> {
        let this = this.const_cast();
        return LvalueRef::bind((this).clone());
    }
}
pub fn test_90() {
    {
        reset_5()
    };
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_113: Value<p7_range_initializer_Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<i32> = array_field_ptr!(
            ({
                p7_range_initializer_Holder::self_(LvalueRef::bind(temporary!(__tmp_113, {
                    Tracked::constructor_1(field_ptr!(__tmp_113.as_pointer(), tracked), 1);
                    (field_ptr!(__tmp_113.as_pointer(), values)).write(Box::<[_]>::from([2, 3]));
                })))
            })
            .const_cast(),
            values
        );
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new((__range1).clone()));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(__range1.offset((2_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut value: i32 = (*__begin1.borrow()).read();
            assert!(({ count_6() }) == 0);
            sum += value;
        }
    }
    assert!(
        (sum == 5)
            && (({ count_6() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct p7_reference_argument_extended_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub tracked: Tracked,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub values: Box<[i32]>,
}
pub fn values_in_91(holder: LvalueRef<Const<p7_reference_argument_extended_Holder>>) -> Ptr<i32> {
    let holder = holder.const_cast();
    return array_field_ptr!(holder, values);
}
pub fn test_92() {
    {
        reset_5()
    };
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_114: Value<p7_reference_argument_extended_Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<i32> = {
            temporary!(__tmp_114, {
                Tracked::constructor_1(field_ptr!(__tmp_114.as_pointer(), tracked), 1);
                (field_ptr!(__tmp_114.as_pointer(), values)).write(Box::<[_]>::from([2, 3]));
            });
            values_in_91(LvalueRef::bind(__tmp_114.as_pointer()))
        };
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new((__range1).clone()));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(__range1.offset((2_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut value: i32 = (*__begin1.borrow()).read();
            assert!(({ count_6() }) == 0);
            sum += value;
        }
    }
    assert!((sum == 5) && (({ count_6() }) == 1));
}
pub fn test_93() {
    {
        reset_5()
    };
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_116: Value<Box<[ Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_115: Value<CxxInitializerList<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Tracked>> = temporary!(
            __tmp_115 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_116, {
                    Tracked::constructor_1(__tmp_116.as_pointer().decay().offset(0), 1);
                    Tracked::constructor_1(__tmp_116.as_pointer().decay().offset(1), 2);
                })
                .decay(),
                2
            )))
        );
        let __begin1: Value<Ptr<Tracked>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Tracked>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let tracked: Ptr<Tracked> = (*__begin1.borrow()).clone();
            assert!(({ count_6() }) == 0);
            sum += field!(tracked, id).read();
        }
    }
    assert!((sum == 3) && (({ count_6() }) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct p7_parameter_object_not_extended_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub tracked: Tracked,
}
pub fn values_of_94(holder: ParameterObject<p7_parameter_object_not_extended_Holder>) -> Ptr<i32> {
    let holder = holder.as_pointer();
    return values_95.with(|v| v.decay());
}
pub fn test_96() {
    {
        reset_5()
    };
    let mut sum: i32 = 0;
    {
        let __range1: Ptr<i32> = {
            temporary!(__tmp_117: Value<p7_parameter_object_not_extended_Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_117, {
                    Tracked::constructor_1(field_ptr!(__tmp_117.as_pointer(), tracked), 1);
                });
                values_of_94(ParameterObject::bind(__tmp_117.as_pointer()))
            }
        };
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new((__range1).clone()));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(__range1.offset((2_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut value: i32 = (*__begin1.borrow()).read();
            assert!(({ count_6() }) == 1);
            sum += value;
        }
    }
    assert!((sum == 5) && (({ count_6() }) == 1));
}
thread_local!(
    static values_95: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([2, 3])));
);
pub fn test_97() {
    {
        reset_5()
    };
    let mut seen: i32 = {
        temporary!(__tmp_119: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_118: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_118,
                Tracked::constructor_1(
                    __tmp_118.as_pointer(),
                    ({
                        temporary!(__tmp_119, Tracked::constructor_1(__tmp_119.as_pointer(), 1));
                        id_of_13(LvalueRef::bind(__tmp_119.as_pointer()))
                    }) + 1
                )
            );
            id_of_13(LvalueRef::bind(__tmp_118.as_pointer()))
        }
    };
    assert!((seen == 2) && (({ count_6() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_98(mut flag: bool) {
    {
        reset_5()
    };
    let mut both: bool = {
        temporary!(__tmp_120: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_121: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_120, Tracked::constructor_1(__tmp_120.as_pointer(), 1));
            id_of_13(LvalueRef::bind(__tmp_120.as_pointer()))
        }) == 1)
            && ((if flag {
                {
                    temporary!(__tmp_121, Tracked::constructor_1(__tmp_121.as_pointer(), 2));
                    id_of_13(LvalueRef::bind(__tmp_121.as_pointer()))
                }
            } else {
                0
            }) == 2)
    };
    assert!((both) && (({ count_6() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_99() {
    {
        reset_5()
    };
    {
        object!(first, Tracked::constructor_1(1));
        temporary!(__tmp_122: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let bound: Ptr<Tracked> =
            temporary!(__tmp_122, Tracked::constructor_1(__tmp_122.as_pointer(), 2));
        object!(last, Tracked::constructor_1(3));
        assert!(field!(bound, id).read() == 2);
    }
    assert!(({ count_6() }) == 3);
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_2.with(|rc| rc.borrow()[__idx0])
        }) == 3)
            && (({
                let __idx0 = (1) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 2)
            && (({
                let __idx0 = (2) as usize;
                destroyed_2.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
thread_local!(
    pub static order_100: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static next_101: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct p8_extended_order_with_statics_Static {
    #[offset(0)]
    pub id: i32,
}
impl p8_extended_order_with_statics_Static {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
}
impl Destructible for p8_extended_order_with_statics_Static {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*order_100.with(Value::clone).borrow_mut())
            [((*next_101.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            field!(this, id).read();
        if field!(this, id).read() == 1 {
            assert!(
                (next_101.with(|rc| *rc.borrow()) == 4)
                    && (({
                        let __idx0 = (0) as usize;
                        order_100.with(|rc| rc.borrow()[__idx0])
                    }) == 4)
                    && (({
                        let __idx0 = (1) as usize;
                        order_100.with(|rc| rc.borrow()[__idx0])
                    }) == 3)
                    && (({
                        let __idx0 = (2) as usize;
                        order_100.with(|rc| rc.borrow()[__idx0])
                    }) == 2)
            );
        }
    }
}
thread_local!(
    pub static first_102: Value<p8_extended_order_with_statics_Static> = {
        let __static: Value<p8_extended_order_with_statics_Static> = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                first_102.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static __static_tmp_0: Value<p8_extended_order_with_statics_Static> = {
        let __static: Value<p8_extended_order_with_statics_Static> = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __static_tmp_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
    pub static bound_103: Ptr<p8_extended_order_with_statics_Static> =
        __static_tmp_0.with(Value::as_pointer);
);
thread_local!(
    pub static last_104: Value<p8_extended_order_with_statics_Static> = {
        let __static: Value<p8_extended_order_with_statics_Static> = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                last_104.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn bind_local_105() {
    let _ = local_106.with(|_| ());
    assert!(field!(local_106.with(Ptr::clone), id).read() == 4);
}
pub fn test_107() {
    assert!(
        ({ (*first_102.with(Value::clone).borrow()).id } == 1)
            && (field!(bound_103.with(Ptr::clone), id).read() == 2)
            && ({ (*last_104.with(Value::clone).borrow()).id } == 3)
            && (next_101.with(|rc| *rc.borrow()) == 0)
    );
    {
        bind_local_105()
    };
}
thread_local!(
    static __static_tmp_1: Value<p8_extended_order_with_statics_Static> = {
        let __static: Value<p8_extended_order_with_statics_Static> = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __static_tmp_1.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
    static local_106: Ptr<p8_extended_order_with_statics_Static> =
        __static_tmp_1.with(Value::as_pointer);
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_16()
    };
    {
        test_17()
    };
    {
        test_18()
    };
    {
        test_20()
    };
    {
        test_21()
    };
    {
        test_22()
    };
    {
        test_24()
    };
    {
        test_27()
    };
    {
        test_28()
    };
    {
        test_31(true)
    };
    {
        test_32(true)
    };
    {
        test_33(false)
    };
    {
        test_34()
    };
    {
        test_35()
    };
    {
        test_36()
    };
    {
        test_37()
    };
    {
        test_38()
    };
    {
        test_40()
    };
    {
        test_42()
    };
    {
        test_43()
    };
    {
        test_44()
    };
    {
        test_45()
    };
    {
        test_46()
    };
    {
        test_47()
    };
    {
        test_48()
    };
    {
        test_49()
    };
    {
        test_50()
    };
    {
        test_51()
    };
    {
        test_52()
    };
    {
        test_53(false)
    };
    {
        test_54(true)
    };
    {
        test_55()
    };
    {
        test_56()
    };
    {
        test_59()
    };
    {
        test_62()
    };
    {
        test_63()
    };
    {
        test_64()
    };
    {
        test_66()
    };
    {
        test_67()
    };
    {
        test_68()
    };
    {
        test_69()
    };
    {
        test_70()
    };
    {
        test_71()
    };
    {
        test_72()
    };
    {
        test_73()
    };
    {
        test_74()
    };
    {
        test_76()
    };
    {
        test_77()
    };
    {
        test_78()
    };
    {
        test_79()
    };
    {
        test_82()
    };
    {
        test_83(true)
    };
    {
        test_84()
    };
    {
        test_85()
    };
    {
        test_87()
    };
    {
        test_88()
    };
    {
        test_89()
    };
    {
        test_90()
    };
    {
        test_92()
    };
    {
        test_93()
    };
    {
        test_96()
    };
    {
        test_97()
    };
    {
        test_98(true)
    };
    {
        test_99()
    };
    {
        test_107()
    };
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Tracked {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_lt_7(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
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
    let _ = destroyed_2.with(|_| ());
    let _ = destructions_3.with(|_| ());
    let _ = constructions_4.with(|_| ());
    let _ = alive_60.with(|_| ());
    let _ = seen_61.with(|_| ());
    let _ = order_100.with(|_| ());
    let _ = next_101.with(|_| ());
    let _ = first_102.with(|_| ());
    let _ = bound_103.with(|_| ());
    let _ = last_104.with(|_| ());
}
