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
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p11_defaulted_move_constructor_is_trivial_MoveOnly {
    #[offset(0)]
    pub value: i32,
}
impl p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p11_defaulted_move_constructor_is_trivial_MoveOnly>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
pub fn pass_1(
    object: p11_defaulted_move_constructor_is_trivial_MoveOnly,
) -> p11_defaulted_move_constructor_is_trivial_MoveOnly {
    let object: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> =
        Rc::new(RefCell::new(object));
    return {
        let __v: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        p11_defaulted_move_constructor_is_trivial_MoveOnly::constructor_3(
            __v.as_pointer(),
            RvalueRef::bind(object.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn test_2() {
    let mut result: p11_defaulted_move_constructor_is_trivial_MoveOnly = {
        pass_1({
            let __v: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p11_defaulted_move_constructor_is_trivial_MoveOnly::constructor_1(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    };
    assert!(result.value == 7);
}
pub fn read_by_value_3(it: ParameterObject<RandomAccessIterator<i32>>) -> i32 {
    let it = it.as_pointer();
    return (Indirection::indirection(((it).clone()).bind_lvalue_const()))
        .as_pointer()
        .read();
}
pub fn test_4() {
    temporary!(__tmp_0: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
    let source: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new(
        temporary!(__tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
        3,
    )));
    let moved: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new((*source.borrow()).clone()));
    assert!({ (*moved.borrow()).size() == 3_usize });
    assert!({ (*source.borrow()).size() == 3_usize });
    object!(mut values, CxxVector<i32>, |values| CxxVector::construct(
        values,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((values).begin()));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_1,
                    Constructor::construct(
                        __tmp_1.as_pointer(),
                        ((it.as_pointer()).bind_rvalue(),)
                    )
                );
                read_by_value_3(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 7
        )
    };
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 7
    );
    object!(moved_it, RandomAccessIterator<i32>, |moved_it| {
        Constructor::construct(moved_it.clone(), ((it.as_pointer()).bind_rvalue(),))
    });
    assert!(
        ((Indirection::indirection((moved_it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 7
    );
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 7
    );
}
thread_local!(
    pub static copies_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct p14_array_member_copied_elementwise_S {
    #[offset(0)]
    pub value: i32,
}
impl p14_array_member_copied_elementwise_S {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p14_array_member_copied_elementwise_S>>,
    ) {
        let other = other.const_cast();
        field!(this, value).write(field!(other, value).read() + 100);
        (*copies_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct p14_array_member_copied_elementwise_WithArray {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub items: Box<[p14_array_member_copied_elementwise_S]>,
}
impl p14_array_member_copied_elementwise_WithArray {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p14_array_member_copied_elementwise_WithArray>>,
    ) {
        let _a0 = _a0.const_cast();
        for __tmp_2 in 0..2 {
            p14_array_member_copied_elementwise_S::constructor_2(
                field_ptr!(this, items).decay().offset(__tmp_2),
                LvalueRef::bind(array_field_ptr!(_a0, items).offset(__tmp_2)),
            );
        }
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p14_array_member_copied_elementwise_WithArray>,
    ) {
        let _a0 = _a0.as_pointer();
        for __tmp_3 in 0..2 {
            p14_array_member_copied_elementwise_S::constructor_2(
                field_ptr!(this, items).decay().offset(__tmp_3),
                LvalueRef::bind(array_field_ptr!(_a0, items).offset(__tmp_3)),
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(16)]
pub struct p14_array_member_copied_elementwise_WithGrid {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2, 2)]
    pub grid: Box<[Box<[p14_array_member_copied_elementwise_S]>]>,
}
impl p14_array_member_copied_elementwise_WithGrid {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p14_array_member_copied_elementwise_WithGrid>>,
    ) {
        let _a0 = _a0.const_cast();
        for __tmp_4 in 0..2 {
            for __tmp_5 in 0..2 {
                p14_array_member_copied_elementwise_S::constructor_2(
                    field_ptr!(this, grid)
                        .decay()
                        .offset(__tmp_4)
                        .decay()
                        .offset(__tmp_5),
                    LvalueRef::bind(
                        array_field_ptr!(_a0, grid)
                            .offset(__tmp_4)
                            .decay()
                            .offset(__tmp_5),
                    ),
                );
            }
        }
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p14_array_member_copied_elementwise_WithGrid>,
    ) {
        let _a0 = _a0.as_pointer();
        for __tmp_6 in 0..2 {
            for __tmp_7 in 0..2 {
                p14_array_member_copied_elementwise_S::constructor_2(
                    field_ptr!(this, grid)
                        .decay()
                        .offset(__tmp_6)
                        .decay()
                        .offset(__tmp_7),
                    LvalueRef::bind(
                        array_field_ptr!(_a0, grid)
                            .offset(__tmp_6)
                            .decay()
                            .offset(__tmp_7),
                    ),
                );
            }
        }
    }
}
pub fn pass_through_6(
    __return: Ptr<p14_array_member_copied_elementwise_WithArray>,
    holder: ParameterObject<p14_array_member_copied_elementwise_WithArray>,
) {
    let holder = holder.as_pointer();
    p14_array_member_copied_elementwise_WithArray::constructor_3(
        __return.clone(),
        RvalueRef::bind((holder).clone()),
    );
    return;
}
pub fn test_7() {
    object!(
        source,
        p14_array_member_copied_elementwise_WithArray,
        |source| {
            {
                p14_array_member_copied_elementwise_S::constructor_1(
                    field_ptr!(source.clone(), items).decay().offset(0),
                    1,
                );
                p14_array_member_copied_elementwise_S::constructor_1(
                    field_ptr!(source.clone(), items).decay().offset(1),
                    2,
                );
            };
        }
    );
    object!(
        copy,
        p14_array_member_copied_elementwise_WithArray::constructor_2(LvalueRef::bind(
            source.as_pointer()
        ))
    );
    assert!(field!(array_elem!(copy.as_pointer(), items, 0), value).read() == 101);
    assert!(field!(array_elem!(copy.as_pointer(), items, 1), value).read() == 102);
    assert!(field!(array_elem!(source.as_pointer(), items, 0), value).read() == 1);
    object!(
        grid_source,
        p14_array_member_copied_elementwise_WithGrid,
        |grid_source| {
            {
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(0)
                            .decay()
                            .offset(0),
                        3,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(0)
                            .decay()
                            .offset(1),
                        4,
                    );
                };
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(1)
                            .decay()
                            .offset(0),
                        5,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(1)
                            .decay()
                            .offset(1),
                        6,
                    );
                };
            };
        }
    );
    object!(
        grid_copy,
        p14_array_member_copied_elementwise_WithGrid::constructor_2(LvalueRef::bind(
            grid_source.as_pointer()
        ))
    );
    assert!({ (*grid_copy.borrow()).grid[(0) as usize][(1) as usize].value } == 104);
    assert!({ (*grid_copy.borrow()).grid[(1) as usize][(0) as usize].value } == 105);
    {
        temporary!(__tmp_8: Value<p14_array_member_copied_elementwise_WithArray > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            field!(
                array_elem!(
                    temporary!(
                        __tmp_8,
                        p14_array_member_copied_elementwise_WithArray::constructor_2(
                            __tmp_8.as_pointer(),
                            LvalueRef::bind(source.as_pointer())
                        )
                    ),
                    items,
                    1
                ),
                value
            )
            .read()
                == 102
        )
    };
    assert!(copies_5.with(|rc| *rc.borrow()) == 8);
}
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
        test_7()
    };
    return 0;
}
thread_local!(
    pub static disable_sized_range_8: Value<bool> = Rc::new(RefCell::new(false));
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
    let _ = copies_5.with(|_| ());
    let _ = disable_sized_range_8.with(|_| ());
}
