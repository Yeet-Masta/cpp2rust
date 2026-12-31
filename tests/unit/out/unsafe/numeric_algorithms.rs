#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_plus_void_ {
    __empty: u8,
}
impl std_plus_void_ {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        __return.write({
            let mut __s = ((*a).clone());
            __s.append_chars((*b).chars());
            __s
        });
        return;
    }
    pub unsafe fn operator_call_1__Bool__Bool(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<bool>,
        b: RvalueRef<bool>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut bool);
        let b = (b.as_ptr() as *mut bool);
        return (((*a) as i32) + ((*b) as i32));
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) + (*b));
    }
    pub unsafe fn operator_call_1_int_ref__Bool(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: RvalueRef<bool>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut bool);
        return ((*a) + ((*b) as i32));
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        a: RvalueRef<Vec<libc::c_char>>,
        b: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        __return.write({
            let mut __s = (std::mem::replace((&mut (*a)), vec![0]));
            __s.append_chars((*b).chars());
            __s
        });
        return;
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        __return.write({
            let mut __s = ((*a).clone());
            __s.append_chars((*b).chars());
            __s
        });
        return;
    }
    pub unsafe fn operator_call_1_int_int(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) + (*b));
    }
    pub unsafe fn operator_call_1_int_ref_int(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) + (*b));
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        a: RvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        __return.write({
            let mut __s = (std::mem::replace((&mut (*a)), vec![0]));
            __s.append_chars((*b).chars());
            __s
        });
        return;
    }
    pub unsafe fn operator_call_1_int__Bool(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: RvalueRef<bool>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut bool);
        return ((*a) + ((*b) as i32));
    }
    pub unsafe fn operator_call_1_int_int_ref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) + (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_void_ {
    __empty: u8,
}
impl std_equal_to_void_ {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) == (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn P_0(x: LvalueRef<Const<Vec<libc::c_char>>>) {
    let x = (x.as_ptr() as *const Vec<libc::c_char>);
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*x))));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
}
pub unsafe fn P_1(x: LvalueRef<Const<i32>>) {
    let x = (x.as_ptr() as *const i32);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*x));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
}
pub unsafe fn show_2(c: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>) {
    let c = (c.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    {
        (*libcc2rs::cout_unsafe()).put(('[' as libc::c_char));
    };
    {
        let mut __begin0: RandomAccessIterator<Vec<libc::c_char>> = (*c).begin();
        let mut __end0: RandomAccessIterator<Vec<libc::c_char>> = (*c).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let x: *const Vec<libc::c_char> =
                &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*x))));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"]\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn show_3(c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = (c.as_ptr() as *const CxxVector<i32>);
    {
        (*libcc2rs::cout_unsafe()).put(('[' as libc::c_char));
    };
    {
        let mut __begin0: RandomAccessIterator<i32> = (*c).begin();
        let mut __end0: RandomAccessIterator<i32> = (*c).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let x: *const i32 = &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const()))
                .as_ptr() as *const i32));
            {
                {
                    (*libcc2rs::cout_unsafe()).put((*x));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"]\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn run_4(
    values: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    last: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let values = (values.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *const Vec<libc::c_char>);
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_2: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0,
                    ({
                        temporary!(__tmp_1 = (v).begin());
                        temporary!(__tmp_2 = (v).end());
                        reduce_5(
                            &raw mut __tmp_0,
                            ParameterObject::bind(&mut __tmp_1),
                            ParameterObject::bind(&mut __tmp_2),
                        )
                    })
                );
                P_0(LvalueRef::bind(&mut __tmp_0))
            })
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_4: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_5: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_3,
                    ({
                        temporary!(__tmp_4 = (v).begin());
                        temporary!(__tmp_5 = (v).end());
                        temporary!(__tmp_6 = (*last).clone());
                        reduce_6(
                            &raw mut __tmp_3,
                            ParameterObject::bind(&mut __tmp_4),
                            ParameterObject::bind(&mut __tmp_5),
                            ParameterObject::bind(&mut __tmp_6),
                            <std_plus_void_>::default(),
                        )
                    })
                );
                P_0(LvalueRef::bind(&mut __tmp_3))
            })
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_8: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_7 = ({
                        temporary!(__tmp_8 = (v).begin());
                        temporary!(__tmp_9 = (v).end());
                        temporary!(__tmp_10 = (v).begin());
                        transform_reduce_7(
                            ParameterObject::bind(&mut __tmp_8),
                            ParameterObject::bind(&mut __tmp_9),
                            ParameterObject::bind(&mut __tmp_10),
                            0,
                            <std_plus_void_>::default(),
                            <std_equal_to_void_>::default(),
                        )
                    })
                );
                P_1(LvalueRef::bind(&mut __tmp_7))
            })
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_12: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_13: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_11,
                    ({
                        temporary!(__tmp_12 = (v).begin());
                        temporary!(__tmp_13 = (v).end());
                        temporary!(__tmp_14 = (*last).clone());
                        transform_reduce_8 ( &raw mut __tmp_11 , ParameterObject::bind(& mut __tmp_12) , ParameterObject::bind(& mut __tmp_13) , ParameterObject::bind(& mut __tmp_14) , <std_plus_void_ >::default() , FnPtr::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | __return: *mut Vec<libc::c_char> , x: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let x = (x.as_ptr() as *const Vec<libc::c_char> ); __return .write ( {let mut __s = ((( * x ) ).clone()); __s.append_chars((( * x ) ).chars()); __s} ) ;
return ;
;
} } ) , )
                    })
                );
                P_0(LvalueRef::bind(&mut __tmp_11))
            })
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_15: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_17: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_15 = (v).begin());
                    temporary!(__tmp_16 = (v).end());
                    temporary!(__tmp_17 = (o).begin());
                    inclusive_scan_9(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_15),
                        ParameterObject::bind(&mut __tmp_16),
                        ParameterObject::bind(&mut __tmp_17),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_18: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_19: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_20: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_18 = (v).begin());
                    temporary!(__tmp_19 = (v).end());
                    temporary!(__tmp_20 = (o).begin());
                    inclusive_scan_10(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_18),
                        ParameterObject::bind(&mut __tmp_19),
                        ParameterObject::bind(&mut __tmp_20),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_21: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_22: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_21 = (v).begin());
                    temporary!(__tmp_22 = (v).end());
                    temporary!(__tmp_23 = (o).begin());
                    temporary!(__tmp_24 = (*last).clone());
                    inclusive_scan_11(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_21),
                        ParameterObject::bind(&mut __tmp_22),
                        ParameterObject::bind(&mut __tmp_23),
                        <std_plus_void_>::default(),
                        ParameterObject::bind(&mut __tmp_24),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_25: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_26: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_27: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_25 = (v).begin());
                    temporary!(__tmp_26 = (v).end());
                    temporary!(__tmp_27 = (o).begin());
                    temporary!(__tmp_28 = (*last).clone());
                    exclusive_scan_12(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_25),
                        ParameterObject::bind(&mut __tmp_26),
                        ParameterObject::bind(&mut __tmp_27),
                        ParameterObject::bind(&mut __tmp_28),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_29: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_30: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_29 = (v).begin());
                    temporary!(__tmp_30 = (v).end());
                    temporary!(__tmp_31 = (o).begin());
                    temporary!(__tmp_32 = (*last).clone());
                    exclusive_scan_13(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_29),
                        ParameterObject::bind(&mut __tmp_30),
                        ParameterObject::bind(&mut __tmp_31),
                        ParameterObject::bind(&mut __tmp_32),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_33: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_34: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_35: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_33 = (v).begin());
                    temporary!(__tmp_34 = (v).end());
                    temporary!(__tmp_35 = (o).begin());
                    transform_inclusive_scan_14 ( &raw mut __v , ParameterObject::bind(& mut __tmp_33) , ParameterObject::bind(& mut __tmp_34) , ParameterObject::bind(& mut __tmp_35) , <std_plus_void_ >::default() , FnPtr::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | __return: *mut Vec<libc::c_char> , x: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let x = (x.as_ptr() as *const Vec<libc::c_char> ); __return .write ( {let mut __s = ((( * x ) ).clone()); __s.append_chars((( * x ) ).chars()); __s} ) ;
return ;
;
} } ) , )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_36: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_37: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_36 = (v).begin());
                    temporary!(__tmp_37 = (v).end());
                    temporary!(__tmp_38 = (o).begin());
                    temporary!(__tmp_39 = (*last).clone());
                    transform_inclusive_scan_15 ( &raw mut __v , ParameterObject::bind(& mut __tmp_36) , ParameterObject::bind(& mut __tmp_37) , ParameterObject::bind(& mut __tmp_38) , <std_plus_void_ >::default() , FnPtr::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | __return: *mut Vec<libc::c_char> , x: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let x = (x.as_ptr() as *const Vec<libc::c_char> ); __return .write ( {let mut __s = ((( * x ) ).clone()); __s.append_chars((( * x ) ).chars()); __s} ) ;
return ;
;
} } ) , ParameterObject::bind(& mut __tmp_39) , )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_40: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_41: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_42: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_43: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_40 = (v).begin());
                    temporary!(__tmp_41 = (v).end());
                    temporary!(__tmp_42 = (o).begin());
                    temporary!(__tmp_43 = (*last).clone());
                    transform_exclusive_scan_16 ( &raw mut __v , ParameterObject::bind(& mut __tmp_40) , ParameterObject::bind(& mut __tmp_41) , ParameterObject::bind(& mut __tmp_42) , ParameterObject::bind(& mut __tmp_43) , <std_plus_void_ >::default() , FnPtr::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | __return: *mut Vec<libc::c_char> , x: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let x = (x.as_ptr() as *const Vec<libc::c_char> ); __return .write ( {let mut __s = ((( * x ) ).clone()); __s.append_chars((( * x ) ).chars()); __s} ) ;
return ;
;
} } ) , )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_44: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_45: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_44 = (v).begin());
                    temporary!(__tmp_45 = (v).end());
                    temporary!(__tmp_46 = (o).begin());
                    partial_sum_17(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_44),
                        ParameterObject::bind(&mut __tmp_45),
                        ParameterObject::bind(&mut __tmp_46),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_47: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_48: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_49: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_47 = (v).begin());
                    temporary!(__tmp_48 = (v).end());
                    temporary!(__tmp_49 = (o).begin());
                    partial_sum_18(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_47),
                        ParameterObject::bind(&mut __tmp_48),
                        ParameterObject::bind(&mut __tmp_49),
                        FnPtr::<
                            fn(
                                *mut Vec<libc::c_char>,
                                LvalueRef<Const<Vec<libc::c_char>>>,
                                LvalueRef<Const<Vec<libc::c_char>>>,
                            ),
                        >::new(
                            |__return: *mut Vec<libc::c_char>,
                             a: LvalueRef<Const<Vec<libc::c_char>>>,
                             b: LvalueRef<Const<Vec<libc::c_char>>>| {
                                unsafe {
                                    let a = (a.as_ptr() as *const Vec<libc::c_char>);
                                    let b = (b.as_ptr() as *const Vec<libc::c_char>);
                                    __return.write({
                                        let mut __s = ((*b).clone());
                                        __s.append_chars((*a).chars());
                                        __s
                                    });
                                    return;
                                }
                            },
                        ),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_50: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_51: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_52: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_50 = (v).begin());
                    temporary!(__tmp_51 = (v).end());
                    temporary!(__tmp_52 = (o).begin());
                    adjacent_difference_19(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_50),
                        ParameterObject::bind(&mut __tmp_51),
                        ParameterObject::bind(&mut __tmp_52),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        show_2(LvalueRef::bind(&v));
        show_2(LvalueRef::bind(&o));
        show_2(LvalueRef::bind(&w));
    }
}
pub unsafe fn run_20(values: LvalueRef<Const<CxxVector<i32>>>, last: LvalueRef<Const<i32>>) {
    let values = (values.as_ptr() as *const CxxVector<i32>);
    let last = (last.as_ptr() as *const i32);
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_54: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_53 = ({
                        temporary!(__tmp_54 = (v).begin());
                        temporary!(__tmp_55 = (v).end());
                        reduce_21(
                            ParameterObject::bind(&mut __tmp_54),
                            ParameterObject::bind(&mut __tmp_55),
                        )
                    })
                );
                P_1(LvalueRef::bind(&mut __tmp_53))
            })
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_58: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_56: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_56 = ({
                        temporary!(__tmp_57 = (v).begin());
                        temporary!(__tmp_58 = (v).end());
                        reduce_22(
                            ParameterObject::bind(&mut __tmp_57),
                            ParameterObject::bind(&mut __tmp_58),
                            (*last),
                            <std_plus_void_>::default(),
                        )
                    })
                );
                P_1(LvalueRef::bind(&mut __tmp_56))
            })
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_60: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_61: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_62: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_59 = ({
                        temporary!(__tmp_60 = (v).begin());
                        temporary!(__tmp_61 = (v).end());
                        temporary!(__tmp_62 = (v).begin());
                        transform_reduce_23(
                            ParameterObject::bind(&mut __tmp_60),
                            ParameterObject::bind(&mut __tmp_61),
                            ParameterObject::bind(&mut __tmp_62),
                            0,
                            <std_plus_void_>::default(),
                            <std_equal_to_void_>::default(),
                        )
                    })
                );
                P_1(LvalueRef::bind(&mut __tmp_59))
            })
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_64: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_63 = ({
                        temporary!(__tmp_64 = (v).begin());
                        temporary!(__tmp_65 = (v).end());
                        transform_reduce_24(
                            ParameterObject::bind(&mut __tmp_64),
                            ParameterObject::bind(&mut __tmp_65),
                            (*last),
                            <std_plus_void_>::default(),
                            FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                                |x: LvalueRef<Const<i32>>| -> i32 {
                                    unsafe {
                                        let x = (x.as_ptr() as *const i32);
                                        return ((*x) + (*x));
                                    }
                                },
                            ),
                        )
                    })
                );
                P_1(LvalueRef::bind(&mut __tmp_63))
            })
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_66 = (v).begin());
                    temporary!(__tmp_67 = (v).end());
                    temporary!(__tmp_68 = (o).begin());
                    inclusive_scan_25(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_66),
                        ParameterObject::bind(&mut __tmp_67),
                        ParameterObject::bind(&mut __tmp_68),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_69 = (v).begin());
                    temporary!(__tmp_70 = (v).end());
                    temporary!(__tmp_71 = (o).begin());
                    inclusive_scan_26(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_69),
                        ParameterObject::bind(&mut __tmp_70),
                        ParameterObject::bind(&mut __tmp_71),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_73: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_74: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_72 = (v).begin());
                    temporary!(__tmp_73 = (v).end());
                    temporary!(__tmp_74 = (o).begin());
                    inclusive_scan_27(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_72),
                        ParameterObject::bind(&mut __tmp_73),
                        ParameterObject::bind(&mut __tmp_74),
                        <std_plus_void_>::default(),
                        (*last),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_75: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_76: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_77: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_75 = (v).begin());
                    temporary!(__tmp_76 = (v).end());
                    temporary!(__tmp_77 = (o).begin());
                    exclusive_scan_28(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_75),
                        ParameterObject::bind(&mut __tmp_76),
                        ParameterObject::bind(&mut __tmp_77),
                        (*last),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_78: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_79: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_80: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_78 = (v).begin());
                    temporary!(__tmp_79 = (v).end());
                    temporary!(__tmp_80 = (o).begin());
                    exclusive_scan_29(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_78),
                        ParameterObject::bind(&mut __tmp_79),
                        ParameterObject::bind(&mut __tmp_80),
                        (*last),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_81: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_82: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_83: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_81 = (v).begin());
                    temporary!(__tmp_82 = (v).end());
                    temporary!(__tmp_83 = (o).begin());
                    transform_inclusive_scan_30(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_81),
                        ParameterObject::bind(&mut __tmp_82),
                        ParameterObject::bind(&mut __tmp_83),
                        <std_plus_void_>::default(),
                        FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                            |x: LvalueRef<Const<i32>>| -> i32 {
                                unsafe {
                                    let x = (x.as_ptr() as *const i32);
                                    return ((*x) + (*x));
                                }
                            },
                        ),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_84: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_85: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_86: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_84 = (v).begin());
                    temporary!(__tmp_85 = (v).end());
                    temporary!(__tmp_86 = (o).begin());
                    transform_inclusive_scan_31(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_84),
                        ParameterObject::bind(&mut __tmp_85),
                        ParameterObject::bind(&mut __tmp_86),
                        <std_plus_void_>::default(),
                        FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                            |x: LvalueRef<Const<i32>>| -> i32 {
                                unsafe {
                                    let x = (x.as_ptr() as *const i32);
                                    return ((*x) + (*x));
                                }
                            },
                        ),
                        (*last),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_87: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_88: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_89: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_87 = (v).begin());
                    temporary!(__tmp_88 = (v).end());
                    temporary!(__tmp_89 = (o).begin());
                    transform_exclusive_scan_32(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_87),
                        ParameterObject::bind(&mut __tmp_88),
                        ParameterObject::bind(&mut __tmp_89),
                        (*last),
                        <std_plus_void_>::default(),
                        FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                            |x: LvalueRef<Const<i32>>| -> i32 {
                                unsafe {
                                    let x = (x.as_ptr() as *const i32);
                                    return ((*x) + (*x));
                                }
                            },
                        ),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_90: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_91: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_92: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_90 = (v).begin());
                    temporary!(__tmp_91 = (v).end());
                    temporary!(__tmp_92 = (o).begin());
                    partial_sum_33(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_90),
                        ParameterObject::bind(&mut __tmp_91),
                        ParameterObject::bind(&mut __tmp_92),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_93: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_94: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_95: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_93 = (v).begin());
                    temporary!(__tmp_94 = (v).end());
                    temporary!(__tmp_95 = (o).begin());
                    partial_sum_34(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_93),
                        ParameterObject::bind(&mut __tmp_94),
                        ParameterObject::bind(&mut __tmp_95),
                        FnPtr::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> i32>::new(
                            |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> i32 {
                                unsafe {
                                    let a = (a.as_ptr() as *const i32);
                                    let b = (b.as_ptr() as *const i32);
                                    return ((*b) + (*a));
                                }
                            },
                        ),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_96: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_97: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_98: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_96 = (v).begin());
                    temporary!(__tmp_97 = (v).end());
                    temporary!(__tmp_98 = (o).begin());
                    adjacent_difference_35(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_96),
                        ParameterObject::bind(&mut __tmp_97),
                        ParameterObject::bind(&mut __tmp_98),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        show_3(LvalueRef::bind(&v));
        show_3(LvalueRef::bind(&o));
        show_3(LvalueRef::bind(&w));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_100: [ Vec<libc::c_char> ; 6] = ZeroInitialization::zero_init());
        temporary!(__tmp_99: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_99,
                Constructor::construct(
                    (&raw mut __tmp_99),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_100 = [
                                std::slice::from_raw_parts(
                                    (c"d".as_ptr()),
                                    (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"b".as_ptr()),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"b".as_ptr()),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"a".as_ptr()),
                                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"e".as_ptr()),
                                    (0..).take_while(|&i| *(c"e".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"c".as_ptr()),
                                    (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                            ]
                        ) as *const Vec<libc::c_char>),
                        6
                    )))
                        .bind_parameter_object(),)
                )
            );
            temporary!(
                __tmp_101 = std::slice::from_raw_parts(
                    (c"z".as_ptr()),
                    (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            run_4(
                LvalueRef::bind(&mut __tmp_99),
                LvalueRef::bind(&mut __tmp_101),
            )
        })
    };
    {
        temporary!(__tmp_102: CxxVector<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_103: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_102,
                Constructor::construct(
                    (&raw mut __tmp_102),
                    ((&mut (CxxInitializerList::new(
                        (&mut ([4, 2, 2, 1, 5, 3,]) as *const i32),
                        6
                    )))
                        .bind_parameter_object(),)
                )
            );
            temporary!(__tmp_103 = 9);
            run_20(
                LvalueRef::bind(&mut __tmp_102),
                LvalueRef::bind(&mut __tmp_103),
            )
        })
    };
    0
}
pub unsafe fn reduce_5(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let mut sum: Vec<libc::c_char> = vec![0];
    let _dtor_sum = DestroyGuard::new(&raw mut sum);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_104: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    sum = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_104 = {
                                let mut __s = (std::mem::replace((&mut sum), vec![0]));
                                __s.append_chars(
                                    (*((Indirection::indirection((first).bind_lvalue_const()))
                                        .as_ptr()
                                        as *mut Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            }
                        )))),
                        vec![0],
                    );
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace((&mut sum), vec![0]));
    return;
}
pub unsafe fn reduce_21(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> i32 {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut sum: i32 = 0_i32;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = ((sum)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return sum;
}
pub unsafe fn reduce_6(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op: std_plus_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_105: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    ( * init ) = std::mem::replace((&mut ( * (temporary!(__tmp_105, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(&raw const op ) , &raw mut __tmp_105 , RvalueRef ::bind ( init ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ) ) ) ), vec![0]) ;
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace((&mut (*init)), vec![0]));
    return;
}
pub unsafe fn reduce_22(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
    mut op: std_plus_void_,
) -> i32 {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            init = std_plus_void_::operator_call_1_int_int_ref(
                LvalueRef::bind(&raw const op),
                RvalueRef::bind(&mut init),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                ),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn transform_reduce_7(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut init: i32,
    mut op1: std_plus_void_,
    mut op2: std_equal_to_void_,
) -> i32 {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_106: bool = ZeroInitialization::zero_init());
                init = ({
                    temporary!(
                        __tmp_106 = ({
                            let _a: *mut Vec<libc::c_char> =
                                &mut (*((Indirection::indirection((first1).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>));
                            let _b: *mut Vec<libc::c_char> =
                                &mut (*((Indirection::indirection((first2).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>));
                            std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const op2 ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , )
                        })
                    );
                    std_plus_void_::operator_call_1_int__Bool(
                        LvalueRef::bind(&raw const op1),
                        RvalueRef::bind(&mut init),
                        RvalueRef::bind(&mut __tmp_106),
                    )
                })
            };
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn transform_reduce_23(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
    mut op1: std_plus_void_,
    mut op2: std_equal_to_void_,
) -> i32 {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_107: bool = ZeroInitialization::zero_init());
                init = ({
                    temporary!(
                        __tmp_107 = ({
                            let _a: *mut i32 =
                                &mut (*((Indirection::indirection((first1).bind_lvalue_const()))
                                    .as_ptr() as *mut i32));
                            let _b: *mut i32 =
                                &mut (*((Indirection::indirection((first2).bind_lvalue_const()))
                                    .as_ptr() as *mut i32));
                            std_equal_to_void_::operator_call_1_int_ref_int_ref(
                                LvalueRef::bind(&raw const op2),
                                LvalueRef::bind(_a),
                                LvalueRef::bind(_b),
                            )
                        })
                    );
                    std_plus_void_::operator_call_1_int__Bool(
                        LvalueRef::bind(&raw const op1),
                        RvalueRef::bind(&mut init),
                        RvalueRef::bind(&mut __tmp_107),
                    )
                })
            };
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn transform_reduce_8(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>)>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_109: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_108: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_108,
                            ({
                                temporary!(
                                    __tmp_109,
                                    op2.call(
                                        &raw mut __tmp_109,
                                        LvalueRef::bind(
                                            &(*((Indirection::indirection(
                                                (first).bind_lvalue_const()
                                            ))
                                            .as_ptr()
                                                as *mut Vec<libc::c_char>))
                                        ),
                                    )
                                );
                                std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(&raw const op1 ) , &raw mut __tmp_108 , RvalueRef ::bind ( init ) , RvalueRef ::bind ( & mut __tmp_109 ) , )
                            })
                        )))),
                        vec![0],
                    );
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace((&mut (*init)), vec![0]));
    return;
}
pub unsafe fn transform_reduce_24(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
) -> i32 {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_110: i32 = ZeroInitialization::zero_init());
                init = ({
                    temporary!(
                        __tmp_110 = op2.call(LvalueRef::bind(
                            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut i32))
                        ),)
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(&raw const op1),
                        RvalueRef::bind(&mut init),
                        RvalueRef::bind(&mut __tmp_110),
                    )
                })
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn transform_exclusive_scan_16(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>)>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: Vec<libc::c_char> = (*init).clone();
            let _dtor_sum = DestroyGuard::new(&raw mut sum);
            {
                temporary!(__tmp_112: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_111: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_111,
                            ({
                                temporary!(
                                    __tmp_112,
                                    op2.call(
                                        &raw mut __tmp_112,
                                        LvalueRef::bind(
                                            &(*((Indirection::indirection(
                                                (first).bind_lvalue_const()
                                            ))
                                            .as_ptr()
                                                as *mut Vec<libc::c_char>))
                                        ),
                                    )
                                );
                                std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(&raw const op1 ) , &raw mut __tmp_111 , RvalueRef ::bind ( init ) , RvalueRef ::bind ( & mut __tmp_112 ) , )
                            })
                        )))),
                        vec![0],
                    );
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_113,) => {
                    (*__tmp_113) = std::mem::replace((&mut sum), vec![0]);
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn transform_exclusive_scan_32(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: i32 = init;
            {
                temporary!(__tmp_114: i32 = ZeroInitialization::zero_init());
                init = ({
                    temporary!(
                        __tmp_114 = op2.call(LvalueRef::bind(
                            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut i32))
                        ),)
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(&raw const op1),
                        RvalueRef::bind(&mut init),
                        RvalueRef::bind(&mut __tmp_114),
                    )
                })
            };
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn transform_inclusive_scan_15(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>)>,
    init: ParameterObject<Vec<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_116: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_115: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_115,
                            ({
                                temporary!(
                                    __tmp_116,
                                    op2.call(
                                        &raw mut __tmp_116,
                                        LvalueRef::bind(
                                            &(*((Indirection::indirection(
                                                (first).bind_lvalue_const()
                                            ))
                                            .as_ptr()
                                                as *mut Vec<libc::c_char>))
                                        ),
                                    )
                                );
                                std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(&raw const op1 ) , &raw mut __tmp_115 , RvalueRef ::bind ( init ) , RvalueRef ::bind ( & mut __tmp_116 ) , )
                            })
                        )))),
                        vec![0],
                    );
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_117,) => {
                    (*__tmp_117) = ((*init).clone());
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn transform_inclusive_scan_31(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
    mut init: i32,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_118: i32 = ZeroInitialization::zero_init());
                init = ({
                    temporary!(
                        __tmp_118 = op2.call(LvalueRef::bind(
                            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut i32))
                        ),)
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(&raw const op1),
                        RvalueRef::bind(&mut init),
                        RvalueRef::bind(&mut __tmp_118),
                    )
                })
            };
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = init;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn transform_inclusive_scan_14(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>)>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    object!(sum, (Vec<libc::c_char>), |sum| op2.call(
        sum,
        LvalueRef::bind(
            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>))
        ),
    ));
    match (
        (((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *mut Vec<libc::c_char>),
    ) {
        (__tmp_119,) => {
            (*__tmp_119) = ((sum).clone());
        }
    };
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_121: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_120: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    sum = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_120,
                            ({
                                temporary!(
                                    __tmp_121,
                                    op2.call(
                                        &raw mut __tmp_121,
                                        LvalueRef::bind(
                                            &(*((Indirection::indirection(
                                                (first).bind_lvalue_const()
                                            ))
                                            .as_ptr()
                                                as *mut Vec<libc::c_char>))
                                        ),
                                    )
                                );
                                std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(&raw const op1 ) , &raw mut __tmp_120 , RvalueRef ::bind ( & mut sum ) , RvalueRef ::bind ( & mut __tmp_121 ) , )
                            })
                        )))),
                        vec![0],
                    );
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_122,) => {
                    (*__tmp_122) = ((sum).clone());
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn transform_inclusive_scan_30(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op1: std_plus_void_,
    mut op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: i32 = op2.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
    ));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_123: i32 = ZeroInitialization::zero_init());
                sum = ({
                    temporary!(
                        __tmp_123 = op2.call(LvalueRef::bind(
                            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut i32))
                        ),)
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(&raw const op1),
                        RvalueRef::bind(&mut sum),
                        RvalueRef::bind(&mut __tmp_123),
                    )
                })
            };
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn exclusive_scan_13(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op: std_plus_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: Vec<libc::c_char> = (*init).clone();
            let _dtor_sum = DestroyGuard::new(&raw mut sum);
            {
                temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    ( * init ) = std::mem::replace((&mut ( * (temporary!(__tmp_124, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(&raw const op ) , &raw mut __tmp_124 , RvalueRef ::bind ( init ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ) ) ) ), vec![0]) ;
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_125,) => {
                    (*__tmp_125) = std::mem::replace((&mut sum), vec![0]);
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn exclusive_scan_29(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
    mut op: std_plus_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: i32 = init;
            init = std_plus_void_::operator_call_1_int_int_ref(
                LvalueRef::bind(&raw const op),
                RvalueRef::bind(&mut init),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                ),
            );
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn exclusive_scan_12(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    init: ParameterObject<Vec<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: Vec<libc::c_char> = (*init).clone();
            let _dtor_sum = DestroyGuard::new(&raw mut sum);
            {
                temporary!(__tmp_126: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_126 = {
                                let mut __s = (std::mem::replace((&mut (*init)), vec![0]));
                                __s.append_chars(
                                    (*((Indirection::indirection((first).bind_lvalue_const()))
                                        .as_ptr()
                                        as *mut Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            }
                        )))),
                        vec![0],
                    );
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_127,) => {
                    (*__tmp_127) = std::mem::replace((&mut sum), vec![0]);
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn exclusive_scan_28(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: i32 = init;
            init = ((init)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn inclusive_scan_11(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut op: std_plus_void_,
    init: ParameterObject<Vec<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_128: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    ( * init ) = std::mem::replace((&mut ( * (temporary!(__tmp_128, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(&raw const op ) , &raw mut __tmp_128 , RvalueRef ::bind ( init ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ) ) ) ), vec![0]) ;
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_129,) => {
                    (*__tmp_129) = ((*init).clone());
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn inclusive_scan_27(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op: std_plus_void_,
    mut init: i32,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            init = std_plus_void_::operator_call_1_int_int_ref(
                LvalueRef::bind(&raw const op),
                RvalueRef::bind(&mut init),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                ),
            );
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = init;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn inclusive_scan_10(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut op: std_plus_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: Vec<libc::c_char> = (*((Indirection::indirection((first).bind_lvalue_const()))
        .as_ptr() as *mut Vec<libc::c_char>))
        .clone();
    let _dtor_sum = DestroyGuard::new(&raw mut sum);
    match (
        (((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *mut Vec<libc::c_char>),
    ) {
        (__tmp_130,) => {
            (*__tmp_130) = ((sum).clone());
        }
    };
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_131: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    sum = std::mem::replace((&mut ( * (temporary!(__tmp_131, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(&raw const op ) , &raw mut __tmp_131 , RvalueRef ::bind ( & mut sum ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ) ) ) ), vec![0]) ;
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_132,) => {
                    (*__tmp_132) = ((sum).clone());
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn inclusive_scan_26(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op: std_plus_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = std_plus_void_::operator_call_1_int_int_ref(
                LvalueRef::bind(&raw const op),
                RvalueRef::bind(&mut sum),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                ),
            );
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn inclusive_scan_9(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: Vec<libc::c_char> = (*((Indirection::indirection((first).bind_lvalue_const()))
        .as_ptr() as *mut Vec<libc::c_char>))
        .clone();
    let _dtor_sum = DestroyGuard::new(&raw mut sum);
    match (
        (((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *mut Vec<libc::c_char>),
    ) {
        (__tmp_133,) => {
            (*__tmp_133) = ((sum).clone());
        }
    };
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_134: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    sum = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_134 = {
                                let mut __s = (std::mem::replace((&mut sum), vec![0]));
                                __s.append_chars(
                                    (*((Indirection::indirection((first).bind_lvalue_const()))
                                        .as_ptr()
                                        as *mut Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            }
                        )))),
                        vec![0],
                    );
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_135,) => {
                    (*__tmp_135) = ((sum).clone());
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn inclusive_scan_25(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = ((sum)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn partial_sum_17(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: Vec<libc::c_char> = (*((Indirection::indirection((first).bind_lvalue_const()))
        .as_ptr() as *mut Vec<libc::c_char>))
        .clone();
    let _dtor_sum = DestroyGuard::new(&raw mut sum);
    match (
        (((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *mut Vec<libc::c_char>),
    ) {
        (__tmp_136,) => {
            (*__tmp_136) = ((sum).clone());
        }
    };
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_137: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    sum = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_137 = {
                                let mut __s = (std::mem::replace((&mut sum), vec![0]));
                                __s.append_chars(
                                    (*((Indirection::indirection((first).bind_lvalue_const()))
                                        .as_ptr()
                                        as *mut Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            }
                        )))),
                        vec![0],
                    );
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_138,) => {
                    (*__tmp_138) = ((sum).clone());
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn partial_sum_33(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = ((sum)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn partial_sum_18(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut op: FnPtr<
        fn(
            *mut Vec<libc::c_char>,
            LvalueRef<Const<Vec<libc::c_char>>>,
            LvalueRef<Const<Vec<libc::c_char>>>,
        ),
    >,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: Vec<libc::c_char> = (*((Indirection::indirection((first).bind_lvalue_const()))
        .as_ptr() as *mut Vec<libc::c_char>))
        .clone();
    let _dtor_sum = DestroyGuard::new(&raw mut sum);
    match (
        (((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *mut Vec<libc::c_char>),
    ) {
        (__tmp_139,) => {
            (*__tmp_139) = ((sum).clone());
        }
    };
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_140: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    sum = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_140,
                            op.call(
                                &raw mut __tmp_140,
                                LvalueRef::bind(&sum),
                                LvalueRef::bind(
                                    &(*((Indirection::indirection((first).bind_lvalue_const()))
                                        .as_ptr()
                                        as *mut Vec<libc::c_char>))
                                ),
                            )
                        )))),
                        vec![0],
                    );
                }
            };
            match (
                (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_141,) => {
                    (*__tmp_141) = ((sum).clone());
                }
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn partial_sum_34(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op: FnPtr<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> i32>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = op.call(
                LvalueRef::bind(&sum),
                LvalueRef::bind(
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                ),
            );
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_difference_19(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut op: std_plus_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut previous: Vec<libc::c_char> =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut Vec<libc::c_char>))
            .clone();
    let _dtor_previous = DestroyGuard::new(&raw mut previous);
    match (
        (((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *mut Vec<libc::c_char>),
    ) {
        (__tmp_142,) => {
            (*__tmp_142) = ((previous).clone());
        }
    };
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut value: Vec<libc::c_char> =
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .clone();
            let _dtor_value = DestroyGuard::new(&raw mut value);
            {
                temporary!(__tmp_145: Vec<libc::c_char> = ZeroInitialization::zero_init());
                match ((((Indirection::indirection((out ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (temporary!(__tmp_145, std_plus_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char_ ( LvalueRef::bind(&raw const op ) , &raw mut __tmp_145 , LvalueRef ::bind ( & mut value ) , RvalueRef ::bind ( & mut previous ) , ) ) as *mut Vec<libc::c_char> ),) { (__tmp_143, __tmp_144,) => { {( * __tmp_143 ) = std::mem::replace((&mut ( * __tmp_144 ) ), vec![0]) ;
} } }
            };
            {
                previous = std::mem::replace((&mut value), vec![0]);
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_difference_35(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op: std_plus_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut previous: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = previous;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut value: i32 =
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) =
                std_plus_void_::operator_call_1_int_ref_int(
                    LvalueRef::bind(&raw const op),
                    LvalueRef::bind(&mut value),
                    RvalueRef::bind(&mut previous),
                );
            previous = value;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn __cpp2rust_init_globals() {}
