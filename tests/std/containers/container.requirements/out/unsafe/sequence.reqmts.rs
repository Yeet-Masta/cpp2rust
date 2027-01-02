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
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p38_insert_range_by_conversion_function_Ratio {
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio;
        return (*this).num;
    }
}
pub unsafe fn test_1() {
    let mut ratios: [p38_insert_range_by_conversion_function_Ratio; 2] = [
        p38_insert_range_by_conversion_function_Ratio { num: 1 },
        p38_insert_range_by_conversion_function_Ratio { num: 2 },
    ];
    object!(longs, CxxVector<i64>, |longs| Constructor::construct(
        longs,
        ()
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut longs).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    &raw mut __tmp_0,
                    ((&mut ((longs).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (ratios.as_mut_ptr())).bind_parameter_object(),
            (&mut (ratios.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
        )
    };
    assert!(((*(longs).element(0_usize)) == (1_i64)) && ((*(longs).element(1_usize)) == (2_i64)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p38_insert_range_best_conversion_function_Level {
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub unsafe fn to_i16(this: LvalueRef<Const<Self>>) -> i16 {
        let this = this.as_ptr() as *const p38_insert_range_best_conversion_function_Level;
        return (*this).raw_ as i16;
    }
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const p38_insert_range_best_conversion_function_Level;
        return ((*this).raw_ as i64) * (100_i64);
    }
}
pub unsafe fn test_2() {
    let mut levels: [p38_insert_range_best_conversion_function_Level; 2] = [
        p38_insert_range_best_conversion_function_Level { raw_: 3 },
        p38_insert_range_best_conversion_function_Level { raw_: 4 },
    ];
    object!(ints, CxxVector<i32>, |ints| Constructor::construct(
        ints,
        ()
    ));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut ints).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    &raw mut __tmp_1,
                    ((&mut ((ints).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (levels.as_mut_ptr())).bind_parameter_object(),
            (&mut (levels.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
        )
    };
    assert!(((*(ints).element(0_usize)) == (3)) && ((*(ints).element(1_usize)) == (4)));
}
pub unsafe fn test_3() {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_3: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        assert!(
            ((*{
                CxxVector::assign_list(
                    (&mut v).bind_lvalue(),
                    (temporary!(
                        __tmp_2 =
                            CxxInitializerList::new(temporary!(__tmp_3 = [4, 5,]) as *const i32, 2)
                    ))
                    .bind_parameter_object(),
                );
                &mut (v)
            })
            .size())
                == (2_usize)
        )
    };
    assert!(((*(v).element(0_usize)) == (4)) && ((*(v).element(1_usize)) == (5)));
    {
        temporary!(__tmp_5: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_4: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            CxxVector::assign_list(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_4 = CxxInitializerList::new(
                        temporary!(__tmp_5 = [6, 7, 8, 9,]) as *const i32,
                        4
                    )
                ))
                .bind_parameter_object(),
            );
        }
    };
    assert!(
        (((v).size()) == (4_usize))
            && ((*(v).element(0_usize)) == (6))
            && ((*(v).element(3_usize)) == (9))
    );
}
pub unsafe fn test_4() {
    object!(
        source,
        (std_unique_ptr_int__std_default_delete_int__, i32),
        |source| {
            temporary!(__tmp_6: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_6,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
                        &raw mut __tmp_6,
                        Box::leak(Box::new(1)) as *mut i32
                    )
                );
                temporary!(__tmp_7 = 2);
                pair_construct_5(
                    source,
                    RvalueRef::bind(&mut __tmp_6),
                    RvalueRef::bind(&mut __tmp_7),
                )
            }
        }
    );
    object!(
        pairs,
        CxxVector<(std_unique_ptr_int__std_default_delete_int__, i32)>,
        |pairs| Constructor::construct(pairs, ())
    );
    {
        temporary!(__tmp_8: RandomAccessIterator<(std_unique_ptr_int__std_default_delete_int__, i32)> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut pairs).bind_lvalue(),
            (temporary!(
                __tmp_8,
                Constructor::construct(
                    &raw mut __tmp_8,
                    ((&mut ((pairs).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut source).bind_rvalue(),
        )
    };
    assert!(
        (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*(pairs).element(0_usize)).0
        ),))
        .as_ptr() as *mut i32))
            == (1)
    );
    assert!({
        let _p: *const std_unique_ptr_int__std_default_delete_int__ = &(source).0;
        operator_eq_0(LvalueRef::bind(_p), std::ptr::null_mut())
    });
    assert!(((source).1) == (2));
}
pub unsafe fn test_6() {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3, 4, 5,]) as *const i32, 5)))
                .bind_parameter_object(),
        )
    ));
    let mut it: RandomAccessIterator<i32> = {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_9,
                Constructor::construct(
                    &raw mut __tmp_9,
                    ((temporary!(
                        __tmp_10,
                        Addition::addition(
                            &raw mut __tmp_10,
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_11,
                Constructor::construct(
                    &raw mut __tmp_11,
                    ((temporary!(
                        __tmp_12,
                        Addition::addition(
                            &raw mut __tmp_12,
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(3_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_13,
                    Addition::addition(
                        &raw mut __tmp_13,
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            )) && ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                as *mut i32))
                == (4))
        )
    };
    assert!(
        (((v).size()) == (3_usize))
            && ((*(v).element(0_usize)) == (1))
            && ((*(v).element(1_usize)) == (4))
            && ((*(v).element(2_usize)) == (5))
    );
    {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut (CxxVector::erase_range(
                    (&mut v).bind_lvalue(),
                    (temporary!(
                        __tmp_14,
                        Constructor::construct(
                            &raw mut __tmp_14,
                            ((&mut ((v).begin())).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_15,
                        Constructor::construct(
                            &raw mut __tmp_15,
                            ((&mut ((v).begin())).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object()
                )))
                    .bind_lvalue_const(),
                (&mut ((v).begin())).bind_lvalue_const()
            )) && (((v).size()) == (3_usize))
        )
    };
    {
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut it).bind_lvalue(),
            (&mut (CxxVector::erase_range(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_16,
                    Constructor::construct(
                        &raw mut __tmp_16,
                        ((temporary!(
                            __tmp_17,
                            Addition::addition(
                                &raw mut __tmp_17,
                                (&mut ((v).begin())).bind_lvalue_const(),
                                (&(1_isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_18,
                    Constructor::construct(
                        &raw mut __tmp_18,
                        ((&mut ((v).end())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )))
                .bind_rvalue(),
        )
        .as_ptr()
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (&mut ((v).end())).bind_lvalue_const()
        )) && (((v).size()) == (1_usize))
    );
}
pub unsafe fn test_7() {
    let mut src: [i32; 5] = [1, 2, 3, 4, 5];
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([7, 8,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
        (&mut (src.as_mut_ptr().offset((5) as isize))).bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (5_usize))
            && ((*(v).element(0_usize)) == (1))
            && ((*(v).element(4_usize)) == (5))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr().offset((1) as isize))).bind_parameter_object(),
        (&mut (src.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (2_usize))
            && ((*(v).element(0_usize)) == (2))
            && ((*(v).element(1_usize)) == (3))
    );
    assert!(((v).capacity()) >= (5_usize));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
        (&mut (src.as_mut_ptr().offset((4) as isize))).bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (4_usize))
            && ((*(v).element(0_usize)) == (1))
            && ((*(v).element(3_usize)) == (4))
    );
    object!(other, CxxVector<i32>, |other| Constructor::construct(
        other,
        (
            (&mut (CxxInitializerList::new(&mut ([9, 10, 11,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut ((other).begin())).bind_parameter_object(),
        (&mut ((other).end())).bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (3_usize))
            && ((*(v).element(0_usize)) == (9))
            && ((*(v).element(2_usize)) == (11))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
    );
    assert!((v).empty());
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p63_assign_input_iterators_Input {
    pub p: *mut i32,
}
impl p63_assign_input_iterators_Input {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const p63_assign_input_iterators_Input;
        return LvalueRef::bind(&mut (*(*this).p));
    }
    pub unsafe fn operator_inc_2(
        this: LvalueRef<Self>,
    ) -> LvalueRef<p63_assign_input_iterators_Input> {
        let this = this.as_ptr() as *mut p63_assign_input_iterators_Input;
        (*this).p.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_3(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> p63_assign_input_iterators_Input {
        let this = this.as_ptr() as *mut p63_assign_input_iterators_Input;
        let mut old: p63_assign_input_iterators_Input = *this;
        (*this).p.prefix_inc();
        return old;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_ptr() as *const p63_assign_input_iterators_Input;
        let other = other.as_ptr() as *const p63_assign_input_iterators_Input;
        return ((*this).p) == ((*other).p);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_ptr() as *const p63_assign_input_iterators_Input;
        let other = other.as_ptr() as *const p63_assign_input_iterators_Input;
        return ((*this).p) != ((*other).p);
    }
}
impl IteratorTraits for p63_assign_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn test_8() {
    let mut src: [i32; 5] = [1, 2, 3, 4, 5];
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([7, 8,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr(),
        }))
            .bind_parameter_object(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr().offset((5) as isize),
        }))
            .bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (5_usize))
            && ((*(v).element(0_usize)) == (1))
            && ((*(v).element(4_usize)) == (5))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr().offset((1) as isize),
        }))
            .bind_parameter_object(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr().offset((3) as isize),
        }))
            .bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (2_usize))
            && ((*(v).element(0_usize)) == (2))
            && ((*(v).element(1_usize)) == (3))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr(),
        }))
            .bind_parameter_object(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr(),
        }))
            .bind_parameter_object(),
    );
    assert!((v).empty());
}
pub unsafe fn test_9() {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    CxxVector::assign_list(
        (&mut v).bind_lvalue(),
        (&mut (CxxInitializerList::new(&mut ([4, 5]) as *const i32, 2))).bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (2_usize))
            && ((*(v).element(0_usize)) == (4))
            && ((*(v).element(1_usize)) == (5))
    );
    CxxVector::assign_list(
        (&mut v).bind_lvalue(),
        (&mut (CxxInitializerList::new(&mut ([6, 7, 8, 9]) as *const i32, 4)))
            .bind_parameter_object(),
    );
    assert!(
        (((v).size()) == (4_usize))
            && ((*(v).element(0_usize)) == (6))
            && ((*(v).element(3_usize)) == (9))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct p67_assign_fill_Element {
    pub value: i32,
}
impl p67_assign_fill_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<p67_assign_fill_Element>>) {
        let other = other.as_ptr() as *const p67_assign_fill_Element;
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyAssignable for p67_assign_fill_Element {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p67_assign_fill_Element>>,
    ) -> LvalueRef<p67_assign_fill_Element> {
        let this = this.as_ptr() as *mut p67_assign_fill_Element;
        let other = other.as_ptr() as *const p67_assign_fill_Element;
        (*this).value = (*other).value;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn test_10() {
    object!(v, CxxVector<p67_assign_fill_Element>, |v| {
        Constructor::construct(v, ())
    });
    {
        temporary!(__tmp_19: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_19,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_19, 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_20: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_20,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_20, 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_21: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            3_usize,
            (temporary!(
                __tmp_21,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_21, 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((v).size()) == (3_usize))
            && (((*(v).element(0_usize)).value) == (7))
            && (((*(v).element(2_usize)).value) == (7))
    );
    {
        temporary!(__tmp_22: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            1_usize,
            (temporary!(
                __tmp_22,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_22, 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!((((v).size()) == (1_usize)) && (((*(v).element(0_usize)).value) == (8)));
    {
        temporary!(__tmp_23: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            5_usize,
            (temporary!(
                __tmp_23,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_23, 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((v).size()) == (5_usize))
            && (((*(v).element(0_usize)).value) == (9))
            && (((*(v).element(4_usize)).value) == (9))
    );
}
pub unsafe fn test_11() {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([4, 5,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    let first: *const i32 = &*(v).front();
    assert!(((*first) == (4)) && ((*(v).front()) == (*(v).element(0_usize))));
}
pub unsafe fn test_12() {
    object!(
        source,
        (std_unique_ptr_int__std_default_delete_int__, i32),
        |source| {
            temporary!(__tmp_24: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_24,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
                        &raw mut __tmp_24,
                        Box::leak(Box::new(1)) as *mut i32
                    )
                );
                temporary!(__tmp_25 = 2);
                pair_construct_5(
                    source,
                    RvalueRef::bind(&mut __tmp_24),
                    RvalueRef::bind(&mut __tmp_25),
                )
            }
        }
    );
    object!(
        pairs,
        CxxVector<(std_unique_ptr_int__std_default_delete_int__, i32)>,
        |pairs| Constructor::construct(pairs, ())
    );
    CxxVector::push_back((&mut pairs).bind_lvalue(), (&mut source).bind_rvalue());
    assert!(
        (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*(pairs).element(0_usize)).0
        ),))
        .as_ptr() as *mut i32))
            == (1)
    );
    assert!({
        let _p: *const std_unique_ptr_int__std_default_delete_int__ = &(source).0;
        operator_eq_0(LvalueRef::bind(_p), std::ptr::null_mut())
    });
    assert!(((source).1) == (2));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    test_4();
    test_6();
    test_7();
    test_8();
    test_9();
    test_10();
    test_11();
    test_12();
    return 0;
}
pub unsafe fn allocator_allocate_13(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_14(
    self_: LvalueRef<CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (std_unique_ptr_int__std_default_delete_int__, i32) {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>;
    return <CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32) > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_15(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_16(
    self_: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut p67_assign_fill_Element {
    let self_ = self_.as_ptr() as *mut CxxAllocator<p67_assign_fill_Element>;
    return <CxxAllocator<p67_assign_fill_Element> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_17(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_18(
    _a0: LvalueRef<Const<CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>>>,
) -> usize {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<(std_unique_ptr_int__std_default_delete_int__, i32)>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_19(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_20(
    _a0: LvalueRef<Const<CxxAllocator<p67_assign_fill_Element>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<p67_assign_fill_Element>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<p67_assign_fill_Element>() as u64) as usize;
}
pub unsafe fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: LvalueRef<p38_insert_range_by_conversion_function_Ratio>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *mut p38_insert_range_by_conversion_function_Ratio;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(
            p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                &raw const (*args),
            )) as i64,
        );
        __p
    };
}
pub unsafe fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<p38_insert_range_best_conversion_function_Level>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut p38_insert_range_best_conversion_function_Level;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(
            p38_insert_range_best_conversion_function_Level::to_i16(LvalueRef::bind(
                &raw const (*args),
            )) as i32,
        );
        __p
    };
}
pub unsafe fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *mut i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_27(
    _a0: LvalueRef<CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>>,
    mut object: *mut (std_unique_ptr_int__std_default_delete_int__, i32),
    args: RvalueRef<(std_unique_ptr_int__std_default_delete_int__, i32)>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>;
    let args = args.as_ptr() as *mut (std_unique_ptr_int__std_default_delete_int__, i32);
    {
        let __p: *mut (std_unique_ptr_int__std_default_delete_int__, i32) =
            (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_28(
    _a0: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut object: *mut p67_assign_fill_Element,
    args: RvalueRef<p67_assign_fill_Element>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p67_assign_fill_Element>;
    let args = args.as_ptr() as *mut p67_assign_fill_Element;
    {
        let __p: *mut p67_assign_fill_Element = (object as *mut ::libc::c_void).cast();
        p67_assign_fill_Element::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut object: *mut p67_assign_fill_Element,
    args: LvalueRef<Const<p67_assign_fill_Element>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p67_assign_fill_Element>;
    let args = args.as_ptr() as *const p67_assign_fill_Element;
    {
        let __p: *mut p67_assign_fill_Element = (object as *mut ::libc::c_void).cast();
        p67_assign_fill_Element::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_30(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_31(
    _a0: LvalueRef<CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>>,
    mut object: *mut (std_unique_ptr_int__std_default_delete_int__, i32),
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<(std_unique_ptr_int__std_default_delete_int__, i32)>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_32(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn allocator_destroy_33(
    _a0: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut object: *mut p67_assign_fill_Element,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<p67_assign_fill_Element>;
}
pub unsafe fn pair_construct_5(
    __return: *mut (std_unique_ptr_int__std_default_delete_int__, i32),
    first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    second: RvalueRef<i32>,
) {
    let first = first.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let second = second.as_ptr() as *mut i32;
    {
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*__return).0,
            RvalueRef::bind(first),
        );
        (&raw mut (*__return).1).write(*second);
    };
    return;
}
impl ConversionFunction<i64> for p38_insert_range_by_conversion_function_Ratio {
    unsafe fn convert(__return: *mut i64, from: RvalueRef<Self>) {
        let from = from.as_ptr() as *mut Self;
        __return.write(Self::to_i32(LvalueRef::bind(&raw const (*from))) as i64);
    }
}
impl ConversionFunction<i32> for p38_insert_range_best_conversion_function_Level {
    unsafe fn convert(__return: *mut i32, from: RvalueRef<Self>) {
        let from = from.as_ptr() as *mut Self;
        __return.write(Self::to_i16(LvalueRef::bind(&raw const (*from))) as i32);
    }
}
impl Swappable for p63_assign_input_iterators_Input {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p63_assign_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_2(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_3(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p67_assign_fill_Element {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        p67_assign_fill_Element::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p67_assign_fill_Element {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        p67_assign_fill_Element::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p63_assign_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_ne(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p63_assign_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
