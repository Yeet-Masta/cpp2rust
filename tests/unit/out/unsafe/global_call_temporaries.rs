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
pub unsafe fn read_1(value: LvalueRef<Const<i32>>) -> i32 {
    let value = value.as_ptr() as *const i32;
    return *value;
}
pub static mut selected_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        read_1(LvalueRef::bind({
            temporary!(__tmp_0 = 0);
            temporary!(__tmp_1 = 0);
            {
                let __a: *const _ = &mut __tmp_0;
                let __b: *const _ = &mut __tmp_1;
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        }))
    }
});
pub static mut x_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut y_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut assigned_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut x_3)) = {
                temporary!(__tmp_2 = 5);
                temporary!(__tmp_3 = 6);
                *{
                    let __a: *const _ = &mut __tmp_2;
                    let __b: *const _ = &mut __tmp_3;
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            };
            *std::cell::LazyCell::force_mut(&mut *&raw mut x_3)
        }
    }
});
pub static mut accumulated_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut y_4)) += {
                temporary!(__tmp_4 = 1);
                temporary!(__tmp_5 = 2);
                *{
                    let __a: *const _ = &mut __tmp_4;
                    let __b: *const _ = &mut __tmp_5;
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            };
            *std::cell::LazyCell::force_mut(&mut *&raw mut y_4)
        }
    }
});
pub static mut call_assigned_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut x_3)) = {
                temporary!(__tmp_6 = 5);
                read_1(LvalueRef::bind(&mut __tmp_6))
            };
            *std::cell::LazyCell::force_mut(&mut *&raw mut x_3)
        }
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Item {
    pub value: i32,
}
pub unsafe fn read_array_8(value: *const [i32; 1]) -> i32 {
    return (*value)[(0) as usize];
}
pub unsafe fn read_record_9(value: LvalueRef<Const<Item>>) -> i32 {
    let value = value.as_ptr() as *const Item;
    return (*value).value;
}
pub static mut aggregate_selected_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_7: [ i32 ; 1] = ZeroInitialization::zero_init());
            temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_10: Item = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_7 = [{
                        temporary!(__tmp_8 = 3);
                        temporary!(__tmp_9 = 4);
                        *{
                            let __a: *const _ = &mut __tmp_8;
                            let __b: *const _ = &mut __tmp_9;
                            if LessThanComparable::is_less(
                                __b.bind_lvalue_const(),
                                __a.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        }
                    },]
                );
                read_array_8(&mut __tmp_7)
            }) + ({
                temporary!(
                    __tmp_10 = Item {
                        value: {
                            temporary!(__tmp_11 = 5);
                            temporary!(__tmp_12 = 6);
                            *{
                                let __a: *const _ = &mut __tmp_11;
                                let __b: *const _ = &mut __tmp_12;
                                if LessThanComparable::is_less(
                                    __a.bind_lvalue_const(),
                                    __b.bind_lvalue_const(),
                                ) {
                                    __b
                                } else {
                                    __a
                                }
                            }
                        },
                    }
                );
                read_record_9(LvalueRef::bind(&mut __tmp_10))
            })
        }
    });
pub static mut left_11: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| unsafe { 3_u64 });
pub static mut right_12: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 7_usize });
pub static mut mapped_selected_13: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_13: u64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_13 = (*std::cell::LazyCell::force_mut(&mut *&raw mut right_12)) as u64
                );
                *{
                    let __a: *const _ =
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut left_11));
                    let __b: *const _ = &mut __tmp_13;
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            }) as usize
        }
    });
pub unsafe fn get_14() -> usize {
    std::cell::LazyCell::force(&*&raw const value_15);
    return *std::cell::LazyCell::force_mut(&mut *&raw mut value_15);
}
static mut value_15: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_14: u64 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_14 = (*std::cell::LazyCell::force_mut(&mut *&raw mut right_12)) as u64
            );
            *{
                let __a: *const _ = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut left_11));
                let __b: *const _ = &mut __tmp_14;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        }) as usize
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub first: i32,
    pub rest: [i32; 2],
}
pub unsafe fn make_16(mut n: i32) -> Pair {
    return Pair {
        first: n,
        rest: [(n) + (1), (n) + (2)],
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut selected_2)) == (0));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut assigned_5)) == (5));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut accumulated_6)) == (2));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut call_assigned_7)) == (5));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut aggregate_selected_10)) == (9));
    std::cell::LazyCell::force(&*&raw const aggregate_static_17);
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut aggregate_static_17)) == (17));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut mapped_selected_13)) == (3_usize));
    assert!((get_14()) == (7_usize));
    {
        let mut choose: i32 = 0;
        'loop_: while (choose) < (2) {
            'for_body: {
                object!(v, CxxVector<i32>, |v| Constructor::construct(v, ()));
                CxxVector::push_back(
                    (&mut v).bind_lvalue(),
                    if choose != 0 {
                        make_16(1).first
                    } else {
                        make_16(2).rest[(1) as usize]
                    },
                );
                assert!((*(v).element(0_usize)) == (if choose != 0 { 1 } else { 4 }));
            }
            choose.prefix_inc();
        }
    }
    return 0;
}
static mut aggregate_static_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: [ i32 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_18: Item = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_15 = [{
                    temporary!(__tmp_16 = 7);
                    temporary!(__tmp_17 = 8);
                    *{
                        let __a: *const _ = &mut __tmp_16;
                        let __b: *const _ = &mut __tmp_17;
                        if LessThanComparable::is_less(
                            __a.bind_lvalue_const(),
                            __b.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                },]
            );
            read_array_8(&mut __tmp_15)
        }) + ({
            temporary!(
                __tmp_18 = Item {
                    value: {
                        temporary!(__tmp_19 = 9);
                        temporary!(__tmp_20 = 10);
                        *{
                            let __a: *const _ = &mut __tmp_19;
                            let __b: *const _ = &mut __tmp_20;
                            if LessThanComparable::is_less(
                                __b.bind_lvalue_const(),
                                __a.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        }
                    },
                }
            );
            read_record_9(LvalueRef::bind(&mut __tmp_18))
        })
    }
});
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const selected_2);
    std::cell::LazyCell::force(&*&raw const x_3);
    std::cell::LazyCell::force(&*&raw const y_4);
    std::cell::LazyCell::force(&*&raw const assigned_5);
    std::cell::LazyCell::force(&*&raw const accumulated_6);
    std::cell::LazyCell::force(&*&raw const call_assigned_7);
    std::cell::LazyCell::force(&*&raw const aggregate_selected_10);
    std::cell::LazyCell::force(&*&raw const left_11);
    std::cell::LazyCell::force(&*&raw const right_12);
    std::cell::LazyCell::force(&*&raw const mapped_selected_13);
}
