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
pub static mut disable_sized_range_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut destroyed_2: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut destructions_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut constructions_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn reset_5() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_3)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)) = 0;
}
pub unsafe fn count_6() -> i32 {
    return *std::cell::LazyCell::force_mut(&mut *&raw mut destructions_3);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Tracked {
    pub id: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)).prefix_inc();
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Tracked;
        return (*this).id;
    }
    pub unsafe fn bump(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Tracked;
        return *(*this).id.prefix_inc();
    }
}
impl Destructible for Tracked {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Tracked;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_3)).postfix_inc())
                as usize] = (*this).id;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Source {
    pub id: i32,
}
impl Source {
    pub unsafe fn to_Tracked(this: LvalueRef<Const<Self>>, __return: *mut Tracked) {
        let this = this.as_ptr() as *const Source;
        Tracked::constructor_1(__return, (*this).id);
        return;
    }
}
impl Destructible for Source {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Source;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_3)).postfix_inc())
                as usize] = -(*this).id;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Plain {
    pub id: i32,
}
impl Destructible for Plain {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Plain;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_3)).postfix_inc())
                as usize] = (*this).id;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Nested {
    pub inner: Plain,
    pub other: i32,
}
pub unsafe fn operator_lt_7(
    left: LvalueRef<Const<Tracked>>,
    right: LvalueRef<Const<Tracked>>,
) -> bool {
    let left = left.as_ptr() as *const Tracked;
    let right = right.as_ptr() as *const Tracked;
    return ((*left).id) < ((*right).id);
}
pub unsafe fn operator_add_8(
    left: LvalueRef<Const<Tracked>>,
    right: LvalueRef<Const<Tracked>>,
) -> i32 {
    let left = left.as_ptr() as *const Tracked;
    let right = right.as_ptr() as *const Tracked;
    return ((*left).id) + ((*right).id);
}
pub unsafe fn make_9(__return: *mut Tracked, mut id: i32) {
    Tracked::constructor_1(__return, id);
    return;
}
pub unsafe fn make_plain_10(__return: *mut Plain, mut id: i32) {
    __return.write(Plain { id: id });
    return;
}
pub unsafe fn make_nested_11(__return: *mut Nested, mut id: i32) {
    __return.write(Nested {
        inner: Plain { id: id },
        other: 0,
    });
    return;
}
pub unsafe fn plain_id_of_12(plain: LvalueRef<Const<Plain>>) -> i32 {
    let plain = plain.as_ptr() as *const Plain;
    return (*plain).id;
}
pub unsafe fn id_of_13(tracked: LvalueRef<Const<Tracked>>) -> i32 {
    let tracked = tracked.as_ptr() as *const Tracked;
    return (*tracked).id;
}
pub unsafe fn identity_14(tracked: LvalueRef<Const<Tracked>>) -> LvalueRef<Const<Tracked>> {
    let tracked = tracked.as_ptr() as *const Tracked;
    return LvalueRef::bind(tracked);
}
pub unsafe fn same_15(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let value = value.as_ptr() as *const i32;
    return LvalueRef::bind(value);
}
pub unsafe fn test_16() {
    reset_5();
    let mut seen: i32 = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        *(({
            temporary!(__tmp_0 = 5);
            same_15(LvalueRef::bind(&mut __tmp_0))
        })
        .as_ptr() as *const i32)
    };
    assert!((seen) == (5));
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        seen = *(({
            temporary!(__tmp_1 = 2.5_f64 as i32);
            same_15(LvalueRef::bind(&mut __tmp_1))
        })
        .as_ptr() as *const i32)
    };
    assert!((seen) == (2));
    let mut alive: bool = {
        temporary!(__tmp_2: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_2, Tracked::constructor_1(&raw mut __tmp_2, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_2))
        }) == (1))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
    {
        object!(local, Tracked::constructor_1(7));
        {
            temporary!(__tmp_3: Tracked = ZeroInitialization::zero_init());
            alive = (({
                temporary!(__tmp_3 = local.clone());
                id_of_13(LvalueRef::bind(&mut __tmp_3))
            }) == (7))
                && ((count_6()) == (1))
        };
        assert!(
            (alive)
                && ((count_6()) == (2))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                    == (7))
        );
    }
}
pub unsafe fn test_17() {
    reset_5();
    let mut id: i32 = {
        temporary!(__tmp_4: Tracked = ZeroInitialization::zero_init());
        (*temporary!(__tmp_4, Tracked::constructor_1(&raw mut __tmp_4, 1))).id
    };
    assert!(((id) == (1)) && ((count_6()) == (1)));
    let mut alive: bool = {
        temporary!(__tmp_5: Tracked = ZeroInitialization::zero_init());
        ((Tracked::get(LvalueRef::bind(
            &(*(temporary!(__tmp_5, make_9(&raw mut __tmp_5, 2,)))),
        ))) == (2))
            && ((count_6()) == (1))
    };
    assert!(alive);
    assert!(
        ((count_6()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (2))
    );
    let mut bumped: i32 = {
        temporary!(__tmp_6: Tracked = ZeroInitialization::zero_init());
        Tracked::bump(LvalueRef::bind(
            &mut (*(temporary!(__tmp_6, make_9(&raw mut __tmp_6, 3,)))),
        ))
    };
    assert!(
        ((bumped) == (4))
            && ((count_6()) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize])
                == (4))
    );
    let mut plain: i32 = {
        temporary!(__tmp_7: Plain = ZeroInitialization::zero_init());
        (*temporary!(__tmp_7 = Plain { id: 5 })).id
    };
    assert!(
        ((plain) == (5))
            && ((count_6()) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(3) as usize])
                == (5))
    );
    let mut inner: i32 = {
        temporary!(__tmp_8: Nested = ZeroInitialization::zero_init());
        (*temporary!(__tmp_8, make_nested_11(&raw mut __tmp_8, 6,)))
            .inner
            .id
    };
    assert!(
        ((inner) == (6))
            && ((count_6()) == (5))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(4) as usize])
                == (6))
    );
}
pub unsafe fn test_18() {
    reset_5();
    let mut id: i32 = {
        temporary!(__tmp_9: [ Tracked ; 2] = ZeroInitialization::zero_init());
        (*temporary!(__tmp_9, {
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_9)[0], 1);
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_9)[1], 2);
        }))[(1) as usize]
            .id
    };
    assert!(((id) == (2)) && ((count_6()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (1))
    );
    let mut alive: bool = {
        temporary!(__tmp_10: [ Tracked ; 2] = ZeroInitialization::zero_init());
        (((*((*(temporary!(__tmp_10, {
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_10)[0], 3);
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_10)[1], 4);
        })))
        .as_mut_ptr()
        .offset((1) as isize)))
        .id) == (4))
            && ((count_6()) == (2))
    };
    assert!((alive) && ((count_6()) == (4)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(3) as usize])
                == (3))
    );
}
pub unsafe fn sum_of_19(list: ParameterObject<CxxInitializerList<Tracked>>) -> i32 {
    let list = list.as_ptr() as *mut CxxInitializerList<Tracked>;
    let mut sum: i32 = 0;
    {
        let mut __begin1: *const Tracked = (*list).begin();
        let mut __end1: *const Tracked = (*list).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let tracked: *const Tracked = &(*__begin1);
            sum += (*tracked).id;
        }
    }
    return sum;
}
pub unsafe fn test_20() {
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_12: [ Tracked ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_11: CxxInitializerList<Tracked> = ZeroInitialization::zero_init());
        (({
            temporary!(
                __tmp_11 = CxxInitializerList::new(
                    temporary!(__tmp_12, {
                        Tracked::constructor_1(&raw mut (*&raw mut __tmp_12)[0], 1);
                        Tracked::constructor_1(&raw mut (*&raw mut __tmp_12)[1], 2);
                    }) as *const Tracked,
                    2
                )
            );
            sum_of_19(ParameterObject::bind(&mut __tmp_11))
        }) == (3))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_6()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_21() {
    reset_5();
    assert!((::std::mem::size_of::<Tracked>()) == (::std::mem::size_of::<Tracked>()));
    object!(declared, Tracked, |declared| make_9(declared, 4,));
    assert!(
        ((declared.id) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)) == (1))
            && ((count_6()) == (0))
    );
}
pub unsafe fn test_22() {
    reset_5();
    {
        temporary!(__tmp_13: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_13, Tracked::constructor_1(&raw mut __tmp_13, 1));
        }
    };
    assert!((count_6()) == (1));
    {
        temporary!(__tmp_14: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14, make_9(&raw mut __tmp_14, 2,));
        }
    };
    assert!((count_6()) == (2));
    {
        temporary!(__tmp_15: Tracked = ZeroInitialization::zero_init());
        &({
            temporary!(__tmp_15, make_9(&raw mut __tmp_15, 3,));
        })
    };
    assert!(
        ((count_6()) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize])
                == (3))
    );
    {
        temporary!(__tmp_16: Plain = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_16 = Plain { id: 4 });
        }
    };
    assert!(
        ((count_6()) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(3) as usize])
                == (4))
    );
    {
        temporary!(__tmp_17: Plain = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_17, make_plain_10(&raw mut __tmp_17, 5,));
        }
    };
    assert!(
        ((count_6()) == (5))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(4) as usize])
                == (5))
    );
}
pub unsafe fn by_value_23(tracked: ParameterObject<Tracked>) -> i32 {
    let tracked = tracked.as_ptr() as *mut Tracked;
    return (*tracked).id;
}
pub unsafe fn test_24() {
    reset_5();
    {
        object!(first, Tracked::constructor_1(1));
        object!(second, Tracked, |second| make_9(second, 2,));
        object!(converted, Tracked::constructor_1(4));
        assert!(((count_6()) == (0)) && ((first.id) == (1)) && ((second.id) == (2)));
        assert!((converted.id) == (4));
    }
    assert!((count_6()) == (3));
    reset_5();
    let mut id: i32 = {
        temporary!(__tmp_18: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_18, Tracked::constructor_1(&raw mut __tmp_18, 3));
            by_value_23(ParameterObject::bind(&mut __tmp_18))
        }
    };
    assert!(((id) == (3)) && ((count_6()) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p4_pointer_into_argument_temporary_Text {
    pub chars: CxxVector<libc::c_char>,
}
impl p4_pointer_into_argument_temporary_Text {
    pub unsafe fn constructor_1(this: *mut Self, mut chars: *const libc::c_char) {
        {
            temporary!(__tmp_19: *const libc::c_char = ZeroInitialization::zero_init());
            temporary!(__tmp_20: *const libc::c_char = ZeroInitialization::zero_init());
            {
                Constructor::construct(&raw mut (*this).chars, ());
                let mut __pos = (*(&raw mut (*this).chars)).end();
                CxxVector::<libc::c_char, CxxAllocator<libc::c_char>>::insert_iterators(
                    (&raw mut (*this).chars).bind_lvalue(),
                    ParameterObject::bind(&raw mut __pos),
                    (temporary!(__tmp_19 = chars)).bind_parameter_object(),
                    (temporary!(__tmp_20 = chars.offset((6) as isize))).bind_parameter_object(),
                );
            }
        };
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const p4_pointer_into_argument_temporary_Text;
        return ((*this).chars).data().cast_const();
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<p4_pointer_into_argument_temporary_Text>,
    ) {
        let _a0 = _a0.as_ptr() as *mut p4_pointer_into_argument_temporary_Text;
        Constructor::construct(&raw mut (*this).chars, ((&mut (*_a0).chars).bind_rvalue(),));
    }
}
pub unsafe fn data_of_25(
    text: LvalueRef<Const<p4_pointer_into_argument_temporary_Text>>,
) -> *const libc::c_char {
    let text = text.as_ptr() as *const p4_pointer_into_argument_temporary_Text;
    return p4_pointer_into_argument_temporary_Text::data(LvalueRef::bind(&raw const (*text)));
}
pub unsafe fn make_26(__return: *mut p4_pointer_into_argument_temporary_Text) {
    p4_pointer_into_argument_temporary_Text::constructor_1(__return, c"hello".as_ptr());
    return;
}
pub unsafe fn test_27() {
    let mut first: libc::c_char = {
        temporary!(__tmp_21: p4_pointer_into_argument_temporary_Text = ZeroInitialization::zero_init());
        *({
            temporary!(__tmp_21, make_26(&raw mut __tmp_21,));
            data_of_25(LvalueRef::bind(&mut __tmp_21))
        })
    };
    assert!((first as i32) == (('h' as libc::c_char) as i32));
}
pub unsafe fn test_28() {
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_22: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_22, Tracked::constructor_1(&raw mut __tmp_22, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_22))
        }) == (1))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
    let mut sum: i32 = {
        temporary!(__tmp_23: Plain = ZeroInitialization::zero_init());
        temporary!(__tmp_24: Plain = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_23 = Plain { id: 2 });
            plain_id_of_12(LvalueRef::bind(&mut __tmp_23))
        }) + ({
            temporary!(__tmp_24, make_plain_10(&raw mut __tmp_24, 3,));
            plain_id_of_12(LvalueRef::bind(&mut __tmp_24))
        })
    };
    assert!(((sum) == (5)) && ((count_6()) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p4_pointer_into_conditional_temporary_Text {
    pub chars: [libc::c_char; 2],
}
impl p4_pointer_into_conditional_temporary_Text {
    pub unsafe fn constructor_1(this: *mut Self, mut first: libc::c_char) {
        (&raw mut (*this).chars).write([first, 0 as libc::c_char]);
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const p4_pointer_into_conditional_temporary_Text;
        return (*this).chars.as_ptr();
    }
}
impl Destructible for p4_pointer_into_conditional_temporary_Text {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut p4_pointer_into_conditional_temporary_Text;
        (*this).chars[(0) as usize] = 0 as libc::c_char;
    }
}
pub unsafe fn data_of_29(
    text: LvalueRef<Const<p4_pointer_into_conditional_temporary_Text>>,
) -> *const libc::c_char {
    let text = text.as_ptr() as *const p4_pointer_into_conditional_temporary_Text;
    return p4_pointer_into_conditional_temporary_Text::data(LvalueRef::bind(&raw const (*text)));
}
pub unsafe fn make_30(
    __return: *mut p4_pointer_into_conditional_temporary_Text,
    mut first: libc::c_char,
) {
    p4_pointer_into_conditional_temporary_Text::constructor_1(__return, first);
    return;
}
pub unsafe fn test_31(mut flag: bool) {
    let mut other: *const libc::c_char = c"x".as_ptr();
    let mut first: libc::c_char = {
        temporary!(__tmp_25: p4_pointer_into_conditional_temporary_Text = ZeroInitialization::zero_init());
        *(if flag {
            {
                temporary!(__tmp_25, make_30(&raw mut __tmp_25, 'h' as libc::c_char,));
                data_of_29(LvalueRef::bind(&mut __tmp_25))
            }
        } else {
            other
        })
    };
    assert!((first as i32) == (('h' as libc::c_char) as i32));
}
pub unsafe fn test_32(mut flag: bool) {
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_26: Tracked = ZeroInitialization::zero_init());
        ((if flag {
            {
                temporary!(__tmp_26, Tracked::constructor_1(&raw mut __tmp_26, 1));
                id_of_13(LvalueRef::bind(&mut __tmp_26))
            }
        } else {
            0
        }) == (1))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_33(mut flag: bool) {
    reset_5();
    let mut taken: bool = {
        temporary!(__tmp_27: Tracked = ZeroInitialization::zero_init());
        (flag)
            && (({
                temporary!(__tmp_27, Tracked::constructor_1(&raw mut __tmp_27, 1));
                id_of_13(LvalueRef::bind(&mut __tmp_27))
            }) == (1))
    };
    assert!((!(taken)) && ((count_6()) == (0)));
    let mut seen: i32 = {
        temporary!(__tmp_28: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_29: Tracked = ZeroInitialization::zero_init());
        if flag {
            {
                temporary!(__tmp_28, Tracked::constructor_1(&raw mut __tmp_28, 2));
                id_of_13(LvalueRef::bind(&mut __tmp_28))
            }
        } else {
            {
                temporary!(__tmp_29, Tracked::constructor_1(&raw mut __tmp_29, 3));
                id_of_13(LvalueRef::bind(&mut __tmp_29))
            }
        }
    };
    assert!(
        ((seen) == (3))
            && ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (3))
    );
    let mut skipped: bool = {
        temporary!(__tmp_30: Tracked = ZeroInitialization::zero_init());
        (!(flag))
            || (({
                temporary!(__tmp_30, Tracked::constructor_1(&raw mut __tmp_30, 4));
                id_of_13(LvalueRef::bind(&mut __tmp_30))
            }) == (4))
    };
    assert!(
        (skipped)
            && ((count_6()) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)) == (1))
    );
}
pub unsafe fn test_34() {
    reset_5();
    let mut seen: i32 = {
        temporary!(__tmp_31: Tracked = ZeroInitialization::zero_init());
        {
            &({
                temporary!(__tmp_31, Tracked::constructor_1(&raw mut __tmp_31, 1));
                id_of_13(LvalueRef::bind(&mut __tmp_31))
            });
            count_6()
        }
    };
    assert!(((seen) == (0)) && ((count_6()) == (1)));
}
pub unsafe fn test_35() {
    reset_5();
    let mut iterations: i32 = 0;
    'loop_: while {
        temporary!(__tmp_32: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_32,
                Tracked::constructor_1(&raw mut __tmp_32, iterations)
            );
            id_of_13(LvalueRef::bind(&mut __tmp_32))
        }) < (3)
    } {
        assert!((count_6()) == ((iterations) + (1)));
        iterations.prefix_inc();
    }
    assert!(((iterations) == (3)) && ((count_6()) == (4)));
}
pub unsafe fn test_36() {
    reset_5();
    let mut id: i32 = {
        temporary!(__tmp_33: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_33, Tracked::constructor_1(&raw mut __tmp_33, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_33))
        }
    };
    let mut seen: i32 = count_6();
    assert!(((id) == (1)) && ((seen) == (1)));
}
pub unsafe fn test_37() {
    reset_5();
    if {
        temporary!(__tmp_34: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_34, Tracked::constructor_1(&raw mut __tmp_34, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_34))
        }) == (1)
    } {
        assert!((count_6()) == (1));
    } else {
        assert!(false);
    }
}
pub unsafe fn test_38() {
    reset_5();
    {
        let mut i: i32 = {
            temporary!(__tmp_35: Tracked = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_35, Tracked::constructor_1(&raw mut __tmp_35, 0));
                id_of_13(LvalueRef::bind(&mut __tmp_35))
            }
        };
        'loop_: while {
            temporary!(__tmp_36: Tracked = ZeroInitialization::zero_init());
            (i) < ({
                temporary!(__tmp_36, Tracked::constructor_1(&raw mut __tmp_36, 2));
                id_of_13(LvalueRef::bind(&mut __tmp_36))
            })
        } {
            'for_body: {
                assert!((count_6()) == (((2) * (i)) + (2)));
            }
            {
                temporary!(__tmp_37: Tracked = ZeroInitialization::zero_init());
                i += {
                    temporary!(__tmp_37, Tracked::constructor_1(&raw mut __tmp_37, 1));
                    id_of_13(LvalueRef::bind(&mut __tmp_37))
                }
            };
        }
    }
    assert!((count_6()) == (6));
}
pub unsafe fn alive_in_return_39() -> bool {
    return {
        temporary!(__tmp_38: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_38, Tracked::constructor_1(&raw mut __tmp_38, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_38))
        }) == (1))
            && ((count_6()) == (0))
    };
}
pub unsafe fn test_40() {
    reset_5();
    assert!(alive_in_return_39());
    assert!((count_6()) == (1));
}
pub unsafe fn seen_by_41(tracked: LvalueRef<Const<Tracked>>) -> i32 {
    let tracked = tracked.as_ptr() as *const Tracked;
    return count_6();
}
pub unsafe fn test_42() {
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_39: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_39, Tracked::constructor_1(&raw mut __tmp_39, 1));
            seen_by_41(LvalueRef::bind(&mut __tmp_39))
        }) == (0))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!((count_6()) == (1));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p4_mem_initializer_Wrapper {
    pub id: i32,
    pub seen: i32,
}
impl p4_mem_initializer_Wrapper {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_mem_initializer_Wrapper {
    fn default() -> Self {
        unsafe {
            p4_mem_initializer_Wrapper {
                id: {
                    temporary!(__tmp_40: Tracked = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_40, Tracked::constructor_1(&raw mut __tmp_40, 1));
                        id_of_13(LvalueRef::bind(&mut __tmp_40))
                    }
                },
                seen: count_6(),
            }
        }
    }
}
pub unsafe fn test_43() {
    reset_5();
    let mut wrapper: p4_mem_initializer_Wrapper = <p4_mem_initializer_Wrapper>::default();
    assert!(((wrapper.id) == (1)) && ((wrapper.seen) == (1)));
}
pub unsafe fn test_44() {
    reset_5();
    switch!(match {
        temporary!(__tmp_41: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_41, Tracked::constructor_1(&raw mut __tmp_41, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_41))
        }
    } {
        __v if __v == 1 => {
            assert!((count_6()) == (1));
            break;
        }
        _ => {
            assert!(false);
        }
    });
    {
        let mut id: i32 = {
            temporary!(__tmp_42: Tracked = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_42, Tracked::constructor_1(&raw mut __tmp_42, 2));
                id_of_13(LvalueRef::bind(&mut __tmp_42))
            }
        };
        if id != 0 {
            assert!(((id) == (2)) && ((count_6()) == (2)));
        }
    }
    {
        let mut id: i32 = {
            temporary!(__tmp_43: Tracked = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_43, Tracked::constructor_1(&raw mut __tmp_43, 3));
                id_of_13(LvalueRef::bind(&mut __tmp_43))
            }
        };
        if (id) == (3) {
            assert!((count_6()) == (3));
        }
    }
    let mut iterations: i32 = 0;
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            temporary!(__tmp_44: Tracked = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_44,
                    Tracked::constructor_1(&raw mut __tmp_44, iterations)
                );
                id_of_13(LvalueRef::bind(&mut __tmp_44))
            }) < (2)
        })
    {
        __do_while = false;
        iterations.prefix_inc();
    }
    assert!(((iterations) == (2)) && ((count_6()) == (5)));
}
pub unsafe fn test_45() {
    let mut round: i32 = 0_i32;
    let mut alive: bool = false;
    goto_block!({
        '__entry: {
            reset_5();
            round = 0;
        }
        'again: {
            alive = {
                temporary!(__tmp_45: Tracked = ZeroInitialization::zero_init());
                (({
                    temporary!(__tmp_45, Tracked::constructor_1(&raw mut __tmp_45, round));
                    id_of_13(LvalueRef::bind(&mut __tmp_45))
                }) == (round))
                    && ((count_6()) == (round))
            };
            assert!(alive);
            if (*round.prefix_inc()) < (2) {
                goto!('again);
            }
            assert!((count_6()) == (2));
        }
    });
}
pub unsafe fn test_46() {
    reset_5();
    let mut values: [i32; 2] = {
        temporary!(__tmp_46: Tracked = ZeroInitialization::zero_init());
        [
            {
                temporary!(__tmp_46, Tracked::constructor_1(&raw mut __tmp_46, 1));
                id_of_13(LvalueRef::bind(&mut __tmp_46))
            },
            count_6(),
        ]
    };
    assert!(
        ((values[(0) as usize]) == (1)) && ((values[(1) as usize]) == (0)) && ((count_6()) == (1))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p4_default_member_initializer_of_constructor_Defaults {
    pub id: i32,
    pub seen: i32,
}
impl p4_default_member_initializer_of_constructor_Defaults {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_default_member_initializer_of_constructor_Defaults {
    fn default() -> Self {
        unsafe {
            p4_default_member_initializer_of_constructor_Defaults {
                id: {
                    temporary!(__tmp_47: Tracked = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_47, Tracked::constructor_1(&raw mut __tmp_47, 1));
                        id_of_13(LvalueRef::bind(&mut __tmp_47))
                    }
                },
                seen: count_6(),
            }
        }
    }
}
pub unsafe fn test_47() {
    reset_5();
    let mut defaults: p4_default_member_initializer_of_constructor_Defaults =
        <p4_default_member_initializer_of_constructor_Defaults>::default();
    assert!(((defaults.id) == (1)) && ((defaults.seen) == (1)) && ((count_6()) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p4_array_initializer_default_arguments_Element {
    pub seen: i32,
}
impl p4_array_initializer_default_arguments_Element {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_ptr() as *const Tracked;
        (&raw mut (*this).seen).write(count_6());
    }
}
pub unsafe fn test_48() {
    reset_5();
    let mut elements: [p4_array_initializer_default_arguments_Element; 2] =
        ZeroInitialization::zero_init();
    {
        temporary!(__tmp_48: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_49: Tracked = ZeroInitialization::zero_init());
        {
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[0],
                LvalueRef::bind(temporary!(
                    __tmp_48,
                    Tracked::constructor_1(&raw mut __tmp_48, 1)
                )),
            );
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[1],
                LvalueRef::bind(temporary!(
                    __tmp_49,
                    Tracked::constructor_1(&raw mut __tmp_49, 1)
                )),
            );
        }
    };
    assert!(
        ((elements[(0) as usize].seen) == (0))
            && ((elements[(1) as usize].seen) == (0))
            && ((count_6()) == (2))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p4_constructor_argument_Wrapper {
    pub id: i32,
    pub seen: i32,
}
impl p4_constructor_argument_Wrapper {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_ptr() as *const Tracked;
        (&raw mut (*this).id).write((*tracked).id);
        (&raw mut (*this).seen).write(count_6());
    }
}
pub unsafe fn test_49() {
    reset_5();
    object!(direct, p4_constructor_argument_Wrapper, |direct| {
        temporary!(__tmp_50: Tracked = ZeroInitialization::zero_init());
        p4_constructor_argument_Wrapper::constructor_1(
            direct,
            LvalueRef::bind(temporary!(
                __tmp_50,
                Tracked::constructor_1(&raw mut __tmp_50, 1)
            )),
        )
    });
    assert!(((direct.id) == (1)) && ((direct.seen) == (0)) && ((count_6()) == (1)));
    object!(copied, p4_constructor_argument_Wrapper, |copied| {
        temporary!(__tmp_51: Tracked = ZeroInitialization::zero_init());
        p4_constructor_argument_Wrapper::constructor_1(
            copied,
            LvalueRef::bind(temporary!(
                __tmp_51,
                Tracked::constructor_1(&raw mut __tmp_51, 2)
            )),
        )
    });
    assert!(((copied.id) == (2)) && ((copied.seen) == (1)) && ((count_6()) == (2)));
}
pub unsafe fn test_50() {
    reset_5();
    let mut run: FnPtr<fn() -> bool> = FnPtr::<fn() -> bool>::new(|| -> bool {
        unsafe {
            return {
                temporary!(__tmp_52: Tracked = ZeroInitialization::zero_init());
                (({
                    temporary!(__tmp_52, Tracked::constructor_1(&raw mut __tmp_52, 1));
                    id_of_13(LvalueRef::bind(&mut __tmp_52))
                }) == (1))
                    && ((count_6()) == (0))
            };
        }
    });
    let mut inner: bool = (run.call()) && ((count_6()) == (1));
    assert!(inner);
}
pub unsafe fn test_51() {
    reset_5();
    let mut id: FnPtr<fn(LvalueRef<Const<Tracked>>) -> i32> =
        FnPtr::<fn(LvalueRef<Const<Tracked>>) -> i32>::new(
            |tracked: LvalueRef<Const<Tracked>>| -> i32 {
                unsafe {
                    let tracked = tracked.as_ptr() as *const Tracked;
                    return (*tracked).id;
                }
            },
        );
    let mut alive: bool = {
        temporary!(__tmp_53: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_53, Tracked::constructor_1(&raw mut __tmp_53, 1));
            id.call(LvalueRef::bind(&mut __tmp_53))
        }) == (1))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!((count_6()) == (1));
}
pub unsafe fn test_52() {
    reset_5();
    let mut sum: i32 = {
        temporary!(__tmp_54: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_55: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_54, Tracked::constructor_1(&raw mut __tmp_54, 1));
            temporary!(__tmp_55, Tracked::constructor_1(&raw mut __tmp_55, 2));
            operator_add_8(
                LvalueRef::bind(&mut __tmp_54),
                LvalueRef::bind(&mut __tmp_55),
            )
        }
    };
    assert!(((sum) == (3)) && ((count_6()) == (2)));
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_57: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_59: Tracked = ZeroInitialization::zero_init());
        (((*match (
            temporary!(__tmp_57, Tracked::constructor_1(&raw mut __tmp_57, 1)) as *const Tracked,
            temporary!(__tmp_59, Tracked::constructor_1(&raw mut __tmp_59, 2)) as *const Tracked,
        ) {
            (__tmp_56, __tmp_58) => {
                let __a: *const _ = __tmp_56;
                let __b: *const _ = __tmp_58;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        })
        .id) == (2))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!((count_6()) == (2));
    reset_5();
    {
        object!(values, CxxVector<Tracked>, |values| Constructor::construct(
            values,
            ()
        ));
        CxxVector::reserve((&mut values).bind_lvalue(), 1_usize);
        {
            temporary!(__tmp_60: Tracked = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut values).bind_lvalue(),
                (temporary!(__tmp_60, Tracked::constructor_1(&raw mut __tmp_60, 3))).bind_rvalue(),
            )
        };
        assert!(((count_6()) == (1)) && (((*(values).element(0_usize)).id) == (3)));
        object!(numbers, CxxVector<i32>, |numbers| Constructor::construct(
            numbers,
            ()
        ));
        CxxVector::push_back((&mut numbers).bind_lvalue(), 5);
        assert!((*(numbers).element(0_usize)) == (5));
    }
    assert!((count_6()) == (2));
}
pub unsafe fn test_53(mut flag: bool) {
    reset_5();
    let mut late: bool = {
        temporary!(__tmp_61: Tracked = ZeroInitialization::zero_init());
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)) == (0))
            && (({
                temporary!(__tmp_61, Tracked::constructor_1(&raw mut __tmp_61, 1));
                id_of_13(LvalueRef::bind(&mut __tmp_61))
            }) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)) == (1))
    };
    assert!(late);
    let mut seen: i32 = {
        temporary!(__tmp_62: Tracked = ZeroInitialization::zero_init());
        if flag {
            {
                temporary!(__tmp_62, Tracked::constructor_1(&raw mut __tmp_62, 2));
                id_of_13(LvalueRef::bind(&mut __tmp_62))
            }
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)
        }
    };
    assert!(
        ((seen) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)) == (1))
            && ((count_6()) == (1))
    );
}
pub unsafe fn test_54(mut flag: bool) {
    reset_5();
    let mut id: i32 = {
        temporary!(__tmp_63: Tracked = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_63,
            if flag {
                make_9(&raw mut __tmp_63, 1);
            } else {
                make_9(&raw mut __tmp_63, 2);
            }
        ))
        .id
    };
    assert!(
        ((id) == (1))
            && ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
    let mut plain: i32 = {
        temporary!(__tmp_64: Plain = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_64,
            if flag {
                make_plain_10(&raw mut __tmp_64, 3);
            } else {
                (&raw mut __tmp_64).write(Plain { id: 4 });
            }
        ))
        .id
    };
    assert!(
        ((plain) == (3))
            && ((count_6()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (3))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_member_function_and_pointer_arguments_Receiver {
    __empty: EmptyObject,
}
impl p4_member_function_and_pointer_arguments_Receiver {
    pub unsafe fn id_of(this: LvalueRef<Const<Self>>, tracked: LvalueRef<Const<Tracked>>) -> i32 {
        let this = this.as_ptr() as *const p4_member_function_and_pointer_arguments_Receiver;
        let tracked = tracked.as_ptr() as *const Tracked;
        return (*tracked).id;
    }
}
pub unsafe fn test_55() {
    reset_5();
    let mut receiver: p4_member_function_and_pointer_arguments_Receiver =
        <p4_member_function_and_pointer_arguments_Receiver>::default();
    let mut alive: bool = {
        temporary!(__tmp_65: Tracked = ZeroInitialization::zero_init());
        (({
            let __object = &raw const receiver;
            temporary!(__tmp_65, Tracked::constructor_1(&raw mut __tmp_65, 1));
            p4_member_function_and_pointer_arguments_Receiver::id_of(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut __tmp_65),
            )
        }) == (1))
            && ((count_6()) == (0))
    };
    assert!((alive) && ((count_6()) == (1)));
    let mut pointer: Option<unsafe fn(LvalueRef<Const<Tracked>>) -> i32> =
        Some(id_of_13 as unsafe fn(LvalueRef<Const<Tracked>>) -> i32);
    {
        temporary!(__tmp_66: Tracked = ZeroInitialization::zero_init());
        alive = (({
            let __callee = pointer;
            temporary!(__tmp_66, Tracked::constructor_1(&raw mut __tmp_66, 2));
            __callee.unwrap()(LvalueRef::bind(&mut __tmp_66))
        }) == (2))
            && ((count_6()) == (1))
    };
    assert!((alive) && ((count_6()) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p4_new_expression_argument_Wrapper {
    pub seen: i32,
}
impl p4_new_expression_argument_Wrapper {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_ptr() as *const Tracked;
        (&raw mut (*this).seen).write(count_6());
    }
}
pub unsafe fn test_56() {
    reset_5();
    let mut wrapper: *mut p4_new_expression_argument_Wrapper = {
        temporary!(__tmp_67: Tracked = ZeroInitialization::zero_init());
        {
            let __p: *mut p4_new_expression_argument_Wrapper =
                Box::leak(Box::new(<p4_new_expression_argument_Wrapper>::zero_init()));
            p4_new_expression_argument_Wrapper::constructor_1(
                __p,
                LvalueRef::bind(temporary!(
                    __tmp_67,
                    Tracked::constructor_1(&raw mut __tmp_67, 1)
                )),
            );
            __p
        }
    };
    assert!((((*wrapper).seen) == (0)) && ((count_6()) == (1)));
    {
        let __p = wrapper;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
pub unsafe fn once_57() -> bool {
    std::cell::LazyCell::force(&*&raw const alive_58);
    return *std::cell::LazyCell::force_mut(&mut *&raw mut alive_58);
}
pub unsafe fn test_59() {
    reset_5();
    assert!((once_57()) && ((count_6()) == (1)));
    assert!(
        (once_57())
            && ((count_6()) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_4)) == (1))
    );
}
static mut alive_58: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_68: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_68, Tracked::constructor_1(&raw mut __tmp_68, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_68))
        }) == (1))
            && ((count_6()) == (0))
    }
});
pub static mut alive_60: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_69: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_69, Tracked::constructor_1(&raw mut __tmp_69, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_69))
        }) == (1))
            && ((count_6()) == (0))
    }
});
pub static mut seen_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { count_6() });
pub unsafe fn test_62() {
    assert!(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_60))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut seen_61)) == (1))
    );
}
pub unsafe fn test_63() {
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_71: Source = ZeroInitialization::zero_init());
        temporary!(__tmp_70: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(
                __tmp_70,
                Source::to_Tracked(
                    LvalueRef::bind(&(*(temporary!(__tmp_71 = Source { id: 1 })))),
                    &raw mut __tmp_70,
                )
            );
            id_of_13(LvalueRef::bind(&mut __tmp_70))
        }) == (1))
            && ((count_6()) == (0))
    };
    assert!((alive) && ((count_6()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (-1_i32))
    );
    {
        temporary!(__tmp_72: Tracked = ZeroInitialization::zero_init());
        alive = (({
            temporary!(__tmp_72, Tracked::constructor_1(&raw mut __tmp_72, 2));
            id_of_13(LvalueRef::bind(&mut __tmp_72))
        }) == (2))
            && ((count_6()) == (2))
    };
    assert!(
        (alive)
            && ((count_6()) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize])
                == (2))
    );
}
pub unsafe fn test_64() {
    reset_5();
    object!(target, Tracked::constructor_1(0));
    {
        temporary!(__tmp_73: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_73, make_9(&raw mut __tmp_73, 1,));
            assign!(target = __tmp_73)
        }
    };
    assert!(
        ((target.id) == (1))
            && ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
    {
        temporary!(__tmp_74: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_74, Tracked::constructor_1(&raw mut __tmp_74, 2));
            assign!(target = __tmp_74)
        }
    };
    assert!(
        ((target.id) == (2))
            && ((count_6()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (2))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p4_return_order_Snapshot {
    pub seen: i32,
}
impl p4_return_order_Snapshot {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_ptr() as *const Tracked;
        (&raw mut (*this).seen).write(count_6());
    }
}
pub unsafe fn build_65() -> p4_return_order_Snapshot {
    object!(local, Tracked::constructor_1(1));
    return {
        temporary!(__tmp_75: Tracked = ZeroInitialization::zero_init());
        {
            let mut __v: p4_return_order_Snapshot = ZeroInitialization::zero_init();
            p4_return_order_Snapshot::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_75,
                    Tracked::constructor_1(&raw mut __tmp_75, 2)
                )),
            );
            __v
        }
    };
}
pub unsafe fn test_66() {
    reset_5();
    let mut snapshot: p4_return_order_Snapshot = build_65();
    assert!(((snapshot.seen) == (0)) && ((count_6()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (1))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p4_contextual_conversion_Truthy {
    pub tracked: Tracked,
}
impl p4_contextual_conversion_Truthy {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const p4_contextual_conversion_Truthy;
        return (count_6()) == (0);
    }
}
pub unsafe fn test_67() {
    reset_5();
    if {
        temporary!(__tmp_76: p4_contextual_conversion_Truthy = ZeroInitialization::zero_init());
        p4_contextual_conversion_Truthy::to_bool(LvalueRef::bind(
            &(*(temporary!(__tmp_76, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_76).tracked, 1);
            }))),
        ))
    } {
        assert!((count_6()) == (1));
    } else {
        assert!(false);
    }
}
pub unsafe fn test_68() {
    reset_5();
    let mut id: i32 = {
        temporary!(__tmp_77: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_77 = lambda!(
                {
                    let tracked: Tracked = {
                        let mut __v: Tracked = ZeroInitialization::zero_init();
                        Tracked::constructor_1(&raw mut __v, 1);
                        __v
                    };
                },
                || -> i32 {
                    return tracked.id;
                }
            )
        ))
        .call()
    };
    assert!(((id) == (1)) && ((count_6()) == (1)));
    let mut alive: bool = {
        temporary!(__tmp_78: FnPtr<fn() -> bool > = ZeroInitialization::zero_init());
        ((*temporary!(
            __tmp_78 = lambda!(
                {
                    let tracked: Tracked = {
                        let mut __v: Tracked = ZeroInitialization::zero_init();
                        Tracked::constructor_1(&raw mut __v, 2);
                        __v
                    };
                },
                || -> bool {
                    return (count_6()) == (1);
                }
            )
        ))
        .call())
            && ((count_6()) == (1))
    };
    assert!(
        (alive)
            && ((count_6()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (2))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p5_default_argument_of_array_element_Element {
    pub seen: i32,
}
impl p5_default_argument_of_array_element_Element {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_ptr() as *const Tracked;
        (&raw mut (*this).seen).write(count_6());
    }
}
pub unsafe fn test_69() {
    reset_5();
    let mut elements: [p5_default_argument_of_array_element_Element; 2] =
        ZeroInitialization::zero_init();
    {
        temporary!(__tmp_80: Tracked = ZeroInitialization::zero_init());
        for __tmp_79 in 0..2 {
            p5_default_argument_of_array_element_Element::constructor_1(
                &raw mut (*&raw mut elements)[__tmp_79],
                LvalueRef::bind(temporary!(
                    __tmp_80,
                    Tracked::constructor_1(&raw mut __tmp_80, 1)
                )),
            );
        }
    };
    assert!(
        ((elements[(0) as usize].seen) == (0))
            && ((elements[(1) as usize].seen) == (1))
            && ((count_6()) == (2))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p5_default_argument_of_new_array_Element {
    pub seen: i32,
}
impl p5_default_argument_of_new_array_Element {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_ptr() as *const Tracked;
        (&raw mut (*this).seen).write(count_6());
    }
}
pub unsafe fn test_70() {
    reset_5();
    let mut elements: *mut p5_default_argument_of_new_array_Element = {
        let __n = (2_usize) as usize;
        let __p: &mut [p5_default_argument_of_new_array_Element] = Box::leak(
            (0..__n)
                .map(|_| <p5_default_argument_of_new_array_Element>::zero_init())
                .collect::<Box<[p5_default_argument_of_new_array_Element]>>(),
        );
        for __i in 0..__n {
            {
                temporary!(__tmp_81: Tracked = ZeroInitialization::zero_init());
                p5_default_argument_of_new_array_Element::constructor_1(
                    &raw mut __p[__i],
                    LvalueRef::bind(temporary!(
                        __tmp_81,
                        Tracked::constructor_1(&raw mut __tmp_81, 1)
                    )),
                )
            };
        }
        __p
    }
    .as_mut_ptr();
    assert!(
        (((*elements.offset((0) as isize)).seen) == (0))
            && (((*elements.offset((1) as isize)).seen) == (1))
            && ((count_6()) == (2))
    );
    {
        let __p = elements;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<p5_default_argument_of_new_array_Element>(),
            )))
        }
    };
}
pub unsafe fn test_71() {
    reset_5();
    {
        temporary!(__tmp_82: Tracked = ZeroInitialization::zero_init());
        let bound: *const Tracked =
            temporary!(__tmp_82, Tracked::constructor_1(&raw mut __tmp_82, 1));
        assert!(((count_6()) == (0)) && (((*bound).id) == (1)));
    }
    assert!(
        ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_72() {
    reset_5();
    {
        temporary!(__tmp_83: Tracked = ZeroInitialization::zero_init());
        let constant: *const Tracked =
            &(*(temporary!(__tmp_83, Tracked::constructor_1(&raw mut __tmp_83, 1))));
        temporary!(__tmp_84: Tracked = ZeroInitialization::zero_init());
        let dynamic: *const Tracked =
            &(*(temporary!(__tmp_84, Tracked::constructor_1(&raw mut __tmp_84, 2))));
        temporary!(__tmp_85: Tracked = ZeroInitialization::zero_init());
        let reinterpreted: *const Tracked =
            &(*(temporary!(__tmp_85, Tracked::constructor_1(&raw mut __tmp_85, 3))));
        temporary!(__tmp_86: Tracked = ZeroInitialization::zero_init());
        let explicit_conversion: *const Tracked =
            &(*(temporary!(__tmp_86, Tracked::constructor_1(&raw mut __tmp_86, 4))));
        assert!((count_6()) == (0));
        assert!((((*constant).id) == (1)) && (((*dynamic).id) == (2)));
        assert!((((*reinterpreted).id) == (3)) && (((*explicit_conversion).id) == (4)));
    }
    assert!((count_6()) == (4));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (3))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(3) as usize])
                == (1))
    );
}
pub unsafe fn test_73() {
    reset_5();
    {
        temporary!(__tmp_87: [ Tracked ; 2] = ZeroInitialization::zero_init());
        let mut list: CxxInitializerList<Tracked> = CxxInitializerList::new(
            temporary!(__tmp_87, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_87)[0], 1);
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_87)[1], 2);
            }) as *const Tracked,
            2,
        );
        assert!(((count_6()) == (0)) && (((list).size()) == (2_usize)));
    }
    assert!(
        ((count_6()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_74() {
    reset_5();
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (2) {
            'for_body: {
                temporary!(__tmp_88: Tracked = ZeroInitialization::zero_init());
                let bound: *const Tracked =
                    temporary!(__tmp_88, Tracked::constructor_1(&raw mut __tmp_88, i));
                assert!(((count_6()) == (i)) && (((*bound).id) == (i)));
            }
            i.prefix_inc();
        }
    }
    assert!((count_6()) == (2));
}
pub unsafe fn leave_early_75() -> i32 {
    temporary!(__tmp_89: Tracked = ZeroInitialization::zero_init());
    let bound: *const Tracked = temporary!(__tmp_89, Tracked::constructor_1(&raw mut __tmp_89, 2));
    if ((*bound).id) == (2) {
        return count_6();
    }
    return -1_i32;
}
pub unsafe fn test_76() {
    goto_block!({
        '__entry: {
            reset_5();
            'loop_: while true {
                temporary!(__tmp_90: Tracked = ZeroInitialization::zero_init());
                let bound: *const Tracked =
                    temporary!(__tmp_90, Tracked::constructor_1(&raw mut __tmp_90, 1));
                if ((*bound).id) == (1) {
                    break;
                };
            }
            assert!((count_6()) == (1));
            assert!(((leave_early_75()) == (1)) && ((count_6()) == (2)));
            {
                temporary!(__tmp_91: Tracked = ZeroInitialization::zero_init());
                let bound: *const Tracked =
                    temporary!(__tmp_91, Tracked::constructor_1(&raw mut __tmp_91, 3));
                if ((*bound).id) == (3) {
                    goto!('out);
                }
            }
        }
        'out: {
            assert!(
                ((count_6()) == (3))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))
                        [(2) as usize])
                        == (3))
            );
        }
    });
}
pub unsafe fn test_77() {
    reset_5();
    {
        temporary!(__tmp_92: Tracked = ZeroInitialization::zero_init());
        let bound: *const Tracked =
            temporary!(__tmp_92, Tracked::constructor_1(&raw mut __tmp_92, 1));
        if ((*bound).id) == (1) {
            assert!((count_6()) == (0));
        }
    }
    assert!((count_6()) == (1));
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_1_converted_initializer_Bits {
    __bits0: [u8; 1],
}
pub unsafe fn test_78() {
    reset_5();
    {
        temporary!(__tmp_93: Tracked = ZeroInitialization::zero_init());
        let converted: *const Tracked = {
            temporary!(__tmp_94: Source = ZeroInitialization::zero_init());
            temporary!(
                __tmp_93,
                Source::to_Tracked(
                    LvalueRef::bind(&(*(temporary!(__tmp_94 = Source { id: 1 })))),
                    &raw mut __tmp_93,
                )
            )
        };
        assert!(
            ((count_6()) == (1))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                    == (-1_i32))
                && (((*converted).id) == (1))
        );
        temporary!(__tmp_95: Tracked = ZeroInitialization::zero_init());
        let constructed: *const Tracked =
            temporary!(__tmp_95, Tracked::constructor_1(&raw mut __tmp_95, 2));
        temporary!(__tmp_96: Tracked = ZeroInitialization::zero_init());
        let listed: *const Tracked =
            temporary!(__tmp_96, Tracked::constructor_1(&raw mut __tmp_96, 3));
        temporary!(__tmp_97: f64 = ZeroInitialization::zero_init());
        let widened: *const f64 = temporary!(__tmp_97 = 4_f64);
        let mut narrow: i32 = 5;
        temporary!(__tmp_98: i64 = ZeroInitialization::zero_init());
        let copied: *const i64 = temporary!(__tmp_98 = narrow as i64);
        narrow = 6;
        let mut bits: p6_1_converted_initializer_Bits = p6_1_converted_initializer_Bits {
            __bits0: [0u8; 1].with_bits::<i32>(0, 4, 7),
        };
        temporary!(__tmp_99: i32 = ZeroInitialization::zero_init());
        let field: *const i32 = temporary!(__tmp_99 = bits.__bits0.bits::<i32>(0, 4));
        match ({ 1 }, &mut (bits.__bits0)) {
            (__tmp_100, __tmp_101) => {
                (*__tmp_101).set_bits::<i32>(0, 4, __tmp_100);
            }
        };
        assert!(((count_6()) == (1)) && (((*constructed).id) == (2)) && (((*listed).id) == (3)));
        assert!(((*widened) == (4_f64)) && ((*copied) == (5_i64)) && ((*field) == (7)));
    }
    assert!((count_6()) == (4));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize])
                == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(3) as usize])
                == (1))
    );
}
pub unsafe fn test_79() {
    reset_5();
    {
        temporary!(__tmp_102: Tracked = ZeroInitialization::zero_init());
        let __decomp_80: *const Tracked = temporary!(__tmp_102, make_9(&raw mut __tmp_102, 1,));
        object!(__decomp_81, Tracked, |__decomp_81| make_9(__decomp_81, 2,));
        assert!(((count_6()) == (0)) && (((*__decomp_80).id) == (1)) && ((__decomp_81.id) == (2)));
    }
    assert!(
        ((count_6()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_82() {
    reset_5();
    {
        temporary!(__tmp_103: Tracked = ZeroInitialization::zero_init());
        let id: *const i32 =
            &(*(temporary!(__tmp_103, Tracked::constructor_1(&raw mut __tmp_103, 1)))).id;
        assert!(((count_6()) == (0)) && ((*id) == (1)));
    }
    assert!(
        ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_83(mut flag: bool) {
    reset_5();
    {
        temporary!(__tmp_104: Tracked = ZeroInitialization::zero_init());
        let parenthesized: *const Tracked =
            temporary!(__tmp_104, Tracked::constructor_1(&raw mut __tmp_104, 1));
        temporary!(__tmp_105: [ Tracked ; 2] = ZeroInitialization::zero_init());
        let element: *const Tracked = &(*(temporary!(__tmp_105, {
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_105)[0], 2);
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_105)[1], 3);
        })))[(0) as usize];
        temporary!(__tmp_106: Tracked = ZeroInitialization::zero_init());
        let member: *const i32 =
            &(*(&mut (*(temporary!(__tmp_106, Tracked::constructor_1(&raw mut __tmp_106, 4))))
                as *mut Tracked)
                .wrapping_byte_offset(
                    (DataMemberPointer::from_offset(::std::mem::offset_of!(Tracked, id) as isize))
                        .offset(),
                )
                .cast::<i32>());
        temporary!(__tmp_107: Tracked = ZeroInitialization::zero_init());
        let cast: *const Tracked =
            &(*(temporary!(__tmp_107, Tracked::constructor_1(&raw mut __tmp_107, 5))));
        temporary!(__tmp_108: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_109: Tracked = ZeroInitialization::zero_init());
        let chosen: *mut Tracked = &mut (*if flag {
            temporary!(__tmp_108, Tracked::constructor_1(&raw mut __tmp_108, 6)) as *mut Tracked
        } else {
            temporary!(__tmp_109, Tracked::constructor_1(&raw mut __tmp_109, 7)) as *mut Tracked
        });
        temporary!(__tmp_110: Tracked = ZeroInitialization::zero_init());
        let last: *mut Tracked = &mut (*({
            0;
            temporary!(__tmp_110, Tracked::constructor_1(&raw mut __tmp_110, 8))
        }));
        assert!((count_6()) == (0));
        assert!((((*parenthesized).id) == (1)) && (((*element).id) == (2)) && ((*member) == (4)));
        assert!((((*cast).id) == (5)) && (((*chosen).id) == (6)) && (((*last).id) == (8)));
    }
    assert!((count_6()) == (7));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (8))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (6))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize])
                == (5))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(3) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(4) as usize])
                == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(5) as usize])
                == (2))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(6) as usize]) == (1));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_recursive_extension_Holder {
    pub tracked: *const Tracked,
}
pub unsafe fn test_84() {
    reset_5();
    {
        temporary!(__tmp_112: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_111: p6_recursive_extension_Holder = ZeroInitialization::zero_init());
        let holder: *const p6_recursive_extension_Holder = temporary!(
            __tmp_111 = p6_recursive_extension_Holder {
                tracked: temporary!(__tmp_112, Tracked::constructor_1(&raw mut __tmp_112, 1)),
            }
        );
        assert!(((count_6()) == (0)) && (((*(*holder).tracked).id) == (1)));
    }
    assert!((count_6()) == (1));
}
pub unsafe fn test_85() {
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_113: Tracked = ZeroInitialization::zero_init());
        (((*(({
            temporary!(__tmp_113, Tracked::constructor_1(&raw mut __tmp_113, 1));
            identity_14(LvalueRef::bind(&mut __tmp_113))
        })
        .as_ptr() as *const Tracked))
            .id)
            == (1))
            && ((count_6()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
}
pub unsafe fn take_86(tracked: RvalueRef<Tracked>) -> i32 {
    let tracked = tracked.as_ptr() as *mut Tracked;
    return (*tracked).id;
}
pub unsafe fn test_87() {
    reset_5();
    let mut alive: bool = {
        temporary!(__tmp_114: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_114, Tracked::constructor_1(&raw mut __tmp_114, 1));
            take_86(RvalueRef::bind(&mut __tmp_114))
        }) == (1))
            && ((count_6()) == (0))
    };
    assert!((alive) && ((count_6()) == (1)));
    {
        temporary!(__tmp_115: Tracked = ZeroInitialization::zero_init());
        alive = ((take_86(RvalueRef::bind(
            &mut (*(temporary!(__tmp_115, Tracked::constructor_1(&raw mut __tmp_115, 2)))),
        ))) == (2))
            && ((count_6()) == (1))
    };
    assert!((alive) && ((count_6()) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_10_parenthesized_aggregate_Holder {
    pub tracked: *const Tracked,
}
pub unsafe fn test_88() {
    reset_5();
    {
        temporary!(__tmp_116: p6_10_parenthesized_aggregate_Holder = ZeroInitialization::zero_init());
        let holder: *const p6_10_parenthesized_aggregate_Holder = {
            temporary!(__tmp_117: Tracked = ZeroInitialization::zero_init());
            temporary!(
                __tmp_116 = p6_10_parenthesized_aggregate_Holder {
                    tracked: temporary!(__tmp_117, Tracked::constructor_1(&raw mut __tmp_117, 1)),
                }
            )
        };
        assert!((count_6()) == (1));
    }
    assert!((count_6()) == (1));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_12_new_initializer_Holder {
    pub id: i32,
    pub tracked: *const Tracked,
}
pub unsafe fn test_89() {
    reset_5();
    let mut holder: *mut p6_12_new_initializer_Holder = {
        temporary!(__tmp_118: Tracked = ZeroInitialization::zero_init());
        Box::leak(Box::new(p6_12_new_initializer_Holder {
            id: 1,
            tracked: temporary!(__tmp_118, Tracked::constructor_1(&raw mut __tmp_118, 2)),
        })) as *mut p6_12_new_initializer_Holder
    };
    assert!(((count_6()) == (1)) && (((*holder).id) == (1)));
    {
        let __p = holder;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_range_initializer_Holder {
    pub tracked: Tracked,
    pub values: [i32; 2],
}
impl p7_range_initializer_Holder {
    pub unsafe fn self_(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<p7_range_initializer_Holder>> {
        let this = this.as_ptr() as *const p7_range_initializer_Holder;
        return LvalueRef::bind(&(*this));
    }
}
pub unsafe fn test_90() {
    reset_5();
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_119: p7_range_initializer_Holder = ZeroInitialization::zero_init());
        let __range1: *const [i32; 2] = &(*((p7_range_initializer_Holder::self_(LvalueRef::bind(
            &(*(temporary!(__tmp_119, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_119).tracked, 1);
                (&raw mut (*&raw mut __tmp_119).values).write([2, 3]);
            }))),
        )))
        .as_ptr()
            as *const p7_range_initializer_Holder))
            .values;
        let mut __begin1: *const i32 = (*__range1).as_ptr();
        let mut __end1: *const i32 = (*__range1).as_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut value: i32 = *__begin1;
            assert!((count_6()) == (0));
            sum += value;
        }
    }
    assert!(
        ((sum) == (5))
            && ((count_6()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize])
                == (1))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_reference_argument_extended_Holder {
    pub tracked: Tracked,
    pub values: [i32; 2],
}
pub unsafe fn values_in_91(
    holder: LvalueRef<Const<p7_reference_argument_extended_Holder>>,
) -> *const [i32; 2] {
    let holder = holder.as_ptr() as *const p7_reference_argument_extended_Holder;
    return &(*holder).values;
}
pub unsafe fn test_92() {
    reset_5();
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_120: p7_reference_argument_extended_Holder = ZeroInitialization::zero_init());
        let __range1: *const [i32; 2] = {
            temporary!(__tmp_120, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_120).tracked, 1);
                (&raw mut (*&raw mut __tmp_120).values).write([2, 3]);
            });
            values_in_91(LvalueRef::bind(&mut __tmp_120))
        };
        let mut __begin1: *const i32 = (*__range1).as_ptr();
        let mut __end1: *const i32 = (*__range1).as_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut value: i32 = *__begin1;
            assert!((count_6()) == (0));
            sum += value;
        }
    }
    assert!(((sum) == (5)) && ((count_6()) == (1)));
}
pub unsafe fn test_93() {
    reset_5();
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_122: [ Tracked ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_121: CxxInitializerList<Tracked> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<Tracked> = temporary!(
            __tmp_121 = CxxInitializerList::new(
                temporary!(__tmp_122, {
                    Tracked::constructor_1(&raw mut (*&raw mut __tmp_122)[0], 1);
                    Tracked::constructor_1(&raw mut (*&raw mut __tmp_122)[1], 2);
                }) as *const Tracked,
                2
            )
        );
        let mut __begin1: *const Tracked = (*__range1).begin();
        let mut __end1: *const Tracked = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let tracked: *const Tracked = &(*__begin1);
            assert!((count_6()) == (0));
            sum += (*tracked).id;
        }
    }
    assert!(((sum) == (3)) && ((count_6()) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_parameter_object_not_extended_Holder {
    pub tracked: Tracked,
}
pub unsafe fn values_of_94(
    holder: ParameterObject<p7_parameter_object_not_extended_Holder>,
) -> *const [i32; 2] {
    let holder = holder.as_ptr() as *mut p7_parameter_object_not_extended_Holder;
    return &(*std::cell::LazyCell::force_mut(&mut *&raw mut values_95));
}
pub unsafe fn test_96() {
    reset_5();
    let mut sum: i32 = 0;
    {
        let __range1: *const [i32; 2] = {
            temporary!(__tmp_123: p7_parameter_object_not_extended_Holder = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_123, {
                    Tracked::constructor_1(&raw mut (*&raw mut __tmp_123).tracked, 1);
                });
                values_of_94(ParameterObject::bind(&mut __tmp_123))
            }
        };
        let mut __begin1: *const i32 = (*__range1).as_ptr();
        let mut __end1: *const i32 = (*__range1).as_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut value: i32 = *__begin1;
            assert!((count_6()) == (1));
            sum += value;
        }
    }
    assert!(((sum) == (5)) && ((count_6()) == (1)));
}
static mut values_95: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [2, 3] });
pub unsafe fn test_97() {
    reset_5();
    let mut seen: i32 = {
        temporary!(__tmp_125: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_124: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_124,
                Tracked::constructor_1(
                    &raw mut __tmp_124,
                    ({
                        temporary!(__tmp_125, Tracked::constructor_1(&raw mut __tmp_125, 1));
                        id_of_13(LvalueRef::bind(&mut __tmp_125))
                    }) + (1)
                )
            );
            id_of_13(LvalueRef::bind(&mut __tmp_124))
        }
    };
    assert!(((seen) == (2)) && ((count_6()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_98(mut flag: bool) {
    reset_5();
    let mut both: bool = {
        temporary!(__tmp_126: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_127: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_126, Tracked::constructor_1(&raw mut __tmp_126, 1));
            id_of_13(LvalueRef::bind(&mut __tmp_126))
        }) == (1))
            && ((if flag {
                {
                    temporary!(__tmp_127, Tracked::constructor_1(&raw mut __tmp_127, 2));
                    id_of_13(LvalueRef::bind(&mut __tmp_127))
                }
            } else {
                0
            }) == (2))
    };
    assert!((both) && ((count_6()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_99() {
    reset_5();
    {
        object!(first, Tracked::constructor_1(1));
        temporary!(__tmp_128: Tracked = ZeroInitialization::zero_init());
        let bound: *const Tracked =
            temporary!(__tmp_128, Tracked::constructor_1(&raw mut __tmp_128, 2));
        object!(last, Tracked::constructor_1(3));
        assert!(((*bound).id) == (2));
    }
    assert!((count_6()) == (3));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(0) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(1) as usize])
                == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_2))[(2) as usize])
                == (1))
    );
}
pub static mut order_100: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 4] });
pub static mut next_101: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p8_extended_order_with_statics_Static {
    pub id: i32,
}
impl p8_extended_order_with_statics_Static {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
}
impl Destructible for p8_extended_order_with_statics_Static {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut p8_extended_order_with_statics_Static;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_100))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_101)).postfix_inc()) as usize] =
            (*this).id;
        if ((*this).id) == (1) {
            assert!(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_101)) == (4))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_100))
                        [(0) as usize])
                        == (4))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_100))
                        [(1) as usize])
                        == (3))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_100))
                        [(2) as usize])
                        == (2))
            );
        }
    }
}
pub static mut first_102: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 1);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut first_102),
                ))
            });
            __static
        }
    });
static mut __static_tmp_0: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 2);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut __static_tmp_0),
                ))
            });
            __static
        }
    });
pub static mut bound_103: std::cell::LazyCell<*const p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __static_tmp_0)
    });
pub static mut last_104: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 3);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut last_104),
                ))
            });
            __static
        }
    });
pub unsafe fn bind_local_105() {
    std::cell::LazyCell::force(&*&raw const local_106);
    assert!(((*(*std::cell::LazyCell::force_mut(&mut *&raw mut local_106))).id) == (4));
}
pub unsafe fn test_107() {
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut first_102)).id) == (1))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut bound_103))).id) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut last_104)).id) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_101)) == (0))
    );
    bind_local_105();
}
static mut __static_tmp_1: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 4);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut __static_tmp_1),
                ))
            });
            __static
        }
    });
static mut local_106: std::cell::LazyCell<*const p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __static_tmp_1)
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_16();
    test_17();
    test_18();
    test_20();
    test_21();
    test_22();
    test_24();
    test_27();
    test_28();
    test_31(true);
    test_32(true);
    test_33(false);
    test_34();
    test_35();
    test_36();
    test_37();
    test_38();
    test_40();
    test_42();
    test_43();
    test_44();
    test_45();
    test_46();
    test_47();
    test_48();
    test_49();
    test_50();
    test_51();
    test_52();
    test_53(false);
    test_54(true);
    test_55();
    test_56();
    test_59();
    test_62();
    test_63();
    test_64();
    test_66();
    test_67();
    test_68();
    test_69();
    test_70();
    test_71();
    test_72();
    test_73();
    test_74();
    test_76();
    test_77();
    test_78();
    test_79();
    test_82();
    test_83(true);
    test_84();
    test_85();
    test_87();
    test_88();
    test_89();
    test_90();
    test_92();
    test_93();
    test_96();
    test_97();
    test_98(true);
    test_99();
    test_107();
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Tracked {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _left: *const Self = a;
            operator_lt_7(LvalueRef::bind(_left), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write((*args).clone());
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_1);
    std::cell::LazyCell::force(&*&raw const destroyed_2);
    std::cell::LazyCell::force(&*&raw const destructions_3);
    std::cell::LazyCell::force(&*&raw const constructions_4);
    std::cell::LazyCell::force(&*&raw const alive_60);
    std::cell::LazyCell::force(&*&raw const seen_61);
    std::cell::LazyCell::force(&*&raw const order_100);
    std::cell::LazyCell::force(&*&raw const next_101);
    std::cell::LazyCell::force(&*&raw const first_102);
    std::cell::LazyCell::force(&*&raw const bound_103);
    std::cell::LazyCell::force(&*&raw const last_104);
}
