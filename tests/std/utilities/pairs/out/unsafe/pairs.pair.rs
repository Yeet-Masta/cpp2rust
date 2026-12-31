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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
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
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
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
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        ({
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn test_1() {
    object!(
        source,
        ((std_unique_ptr_int__std_default_delete_int__, i32)),
        |source| {
            temporary!(__tmp_0: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        &raw mut __tmp_0,
                        (Box::leak(Box::new(1)) as *mut i32)
                    )
                );
                temporary!(__tmp_1 = 2);
                pair_construct_2(
                    source,
                    RvalueRef::bind(&mut __tmp_0),
                    RvalueRef::bind(&mut __tmp_1),
                )
            })
        }
    );
    object!(
        target,
        ((std_unique_ptr_int__std_default_delete_int__, i32)),
        |target| Constructor::construct((target), ((&mut source).bind_rvalue(),))
    );
    assert!(
        ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (target).0
        ),))
        .as_ptr() as *mut i32))
            == (1))
    );
    assert!((((target).1) == (2)));
    assert!(
        ({
            let _p: *const std_unique_ptr_int__std_default_delete_int__ = &(source).0;
            operator_eq_0(LvalueRef::bind(_p), std::ptr::null_mut())
        })
    );
    assert!((((source).1) == (2)));
}
pub unsafe fn test_3() {
    object!(
        owner,
        std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
            (Box::leak(Box::new(3)) as *mut i32)
        )
    );
    object!(
        moved,
        ((std_unique_ptr_int__std_default_delete_int__, i32)),
        |moved| {
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_2 = 1);
                pair_construct_2(
                    moved,
                    RvalueRef::bind(&mut owner),
                    RvalueRef::bind(&mut __tmp_2),
                )
            })
        }
    );
    assert!(
        ((std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const owner),))
            .is_null())
    );
    assert!(
        ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (moved).0
        ),))
        .as_ptr() as *mut i32))
            == (3))
    );
    assert!((((moved).1) == (1)));
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut moved_text: (Vec<libc::c_char>, i32) = ((std::mem::replace((&mut text), vec![0])), (2));
    let _dtor_moved_text = DestroyGuard::new(&raw mut moved_text);
    assert!(
        (((moved_text).0) == {
            std::slice::from_raw_parts(
                (c"abc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    object!(values, (CxxVector<i32>), |values| Constructor::construct(
        (values),
        ((2_usize), (&mut (7)).bind_lvalue_const())
    ));
    let mut copied: (CxxVector<i32>, i32) = (((values).clone()), (3));
    let _dtor_copied = DestroyGuard::new(&raw mut copied);
    assert!((((values).size()) == (2_usize)));
    assert!((((((copied).0).size()) == (2_usize)) && ((*((copied).0).element((1_usize))) == (7))));
    let mut referent: i32 = 5;
    let mut bound: (LvalueRef<Const<i32>>, libc::c_char) =
        ((&mut referent).bind_lvalue_const(), ('c' as libc::c_char));
    referent = 6;
    assert!(((*((bound).0.as_ptr() as *const i32)) == (6)));
    assert!((((bound).0.as_ptr() as *const i32) == ((&mut referent as *mut i32).cast_const())));
    assert!(((((bound).1) as i32) == (('c' as libc::c_char) as i32)));
}
pub unsafe fn test_4() {
    object!(
        source,
        ((i32, std_unique_ptr_int__std_default_delete_int__)),
        |source| {
            temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_4: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_3 = 0);
                temporary!(
                    __tmp_4,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        &raw mut __tmp_4,
                        (Box::leak(Box::new(81)) as *mut i32)
                    )
                );
                pair_construct_5(
                    source,
                    RvalueRef::bind(&mut __tmp_3),
                    RvalueRef::bind(&mut __tmp_4),
                )
            })
        }
    );
    let mut original: *mut i32 =
        std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (source).1));
    object!(
        converted,
        ((i64, std_unique_ptr_int__std_default_delete_int__)),
        |converted| Constructor::construct((converted), ((&mut source).bind_rvalue(),))
    );
    assert!((((converted).0) == (0_i64)));
    assert!(
        ((std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(
            &raw const (converted).1
        ),)) == (original))
    );
    assert!(
        ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (converted).1
        ),))
        .as_ptr() as *mut i32))
            == (81))
    );
    assert!(
        ((std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(
            &raw const (source).1
        ),))
        .is_null())
    );
}
pub unsafe fn test_6() {
    object!(
        source,
        ((i32, std_unique_ptr_int__std_default_delete_int__)),
        |source| {
            temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_6: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_5 = 4);
                temporary!(
                    __tmp_6,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        &raw mut __tmp_6,
                        (Box::leak(Box::new(9)) as *mut i32)
                    )
                );
                pair_construct_5(
                    source,
                    RvalueRef::bind(&mut __tmp_5),
                    RvalueRef::bind(&mut __tmp_6),
                )
            })
        }
    );
    let mut original: *mut i32 =
        std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (source).1));
    let mut target: (i64, std_unique_ptr_int__std_default_delete_int__) = (
        0_i64,
        <std_unique_ptr_int__std_default_delete_int__>::default_constructed(),
    );
    let _dtor_target = DestroyGuard::new(&raw mut target);
    AssignableFrom::assign_from((&mut target).bind_lvalue(), (&mut source).bind_rvalue()).as_ptr();
    assert!((((target).0) == (4_i64)));
    assert!(
        ((std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(
            &raw const (target).1
        ),)) == (original))
    );
    assert!(
        ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (target).1
        ),))
        .as_ptr() as *mut i32))
            == (9))
    );
    assert!(
        ((std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(
            &raw const (source).1
        ),))
        .is_null())
    );
}
pub unsafe fn test_7() {
    let mut a: (i32, i32) = ((1), (2));
    let mut b: (i32, i32) = ((1), (3));
    let mut c: (i32, i32) = ((2), (0));
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))
    );
    assert!(
        (!(NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut b).bind_lvalue_const(), (&mut c).bind_lvalue_const()))
    );
    assert!(
        (!LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut a).bind_lvalue_const()))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut b).bind_lvalue_const(), (&mut c).bind_lvalue_const()))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (!LessThanComparable::is_less((&mut c).bind_lvalue_const(), (&mut a).bind_lvalue_const()))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
    let mut ordered: bool =
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
            && (LessThanComparable::is_less(
                (&mut b).bind_lvalue_const(),
                (&mut c).bind_lvalue_const(),
            ));
    assert!((ordered));
}
pub unsafe fn test_8() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    let mut to_y: (LvalueRef<i32>, i32) = ((&mut y).bind_lvalue(), (5));
    CopyAssignable::copy_assign((&mut to_x).bind_lvalue(), (&mut to_y).bind_lvalue_const())
        .as_ptr();
    assert!(((x) == (2)));
    assert!((((to_x).0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    assert!((((to_x).1) == (5)));
    y = 9;
    assert!(((*((to_x).0.as_ptr() as *mut i32)) == (2)));
    let mut u: i32 = 1;
    let mut v: i32 = 2;
    let mut at_u: (*mut i32, i32) = ((&mut u as *mut i32), (0));
    let mut at_v: (*mut i32, i32) = ((&mut v as *mut i32), (5));
    CopyAssignable::copy_assign((&mut at_u).bind_lvalue(), (&mut at_v).bind_lvalue_const())
        .as_ptr();
    assert!(((u) == (1)));
    assert!((((at_u).0) == (&mut v as *mut i32)));
}
pub unsafe fn test_9() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    let mut to_y: (LvalueRef<i32>, i32) = ((&mut y).bind_lvalue(), (5));
    MoveAssignable::move_assign((&mut to_x).bind_lvalue(), (&mut to_y).bind_rvalue()).as_ptr();
    assert!(((x) == (2)));
    assert!(((y) == (2)));
    assert!((((to_x).0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
}
pub unsafe fn test_10() {
    let mut x: i32 = 4;
    let mut y: i32 = 4;
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    let mut to_y: (LvalueRef<i32>, i32) = ((&mut y).bind_lvalue(), (0));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut to_x).bind_lvalue_const(),
            (&mut to_y).bind_lvalue_const()
        ))
    );
    y = 5;
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut to_x).bind_lvalue_const(),
            (&mut to_y).bind_lvalue_const()
        ))
    );
}
pub unsafe fn test_11() {
    let mut x: i32 = 1;
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    (*((*(to_x).get_mut::<0>()).as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    (*(to_x).get_mut::<1>()) = 3;
    assert!((((to_x).1) == (3)));
}
pub unsafe fn test_12() {
    let mut x: i32 = 1;
    let mut read_only: (LvalueRef<Const<i32>>, i32) = ((&mut x).bind_lvalue_const(), (0));
    x = 5;
    assert!(((*((read_only).0.as_ptr() as *const i32)) == (5)));
    assert!((((read_only).0.as_ptr() as *const i32) == ((&mut x as *mut i32).cast_const())));
}
pub unsafe fn test_13() {
    let mut x: i32 = 2;
    let mut owned: (RvalueRef<i32>, i32) = ((&mut x).bind_rvalue(), (0));
    (*((owned).0.as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    assert!((((owned).0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut to_a: (RvalueRef<i32>, i32) = ((&mut a).bind_rvalue(), (0));
    let mut to_b: (RvalueRef<i32>, i32) = ((&mut b).bind_rvalue(), (0));
    MoveAssignable::move_assign((&mut to_a).bind_lvalue(), (&mut to_b).bind_rvalue()).as_ptr();
    assert!(((a) == (2)));
    assert!((((to_a).0.as_ptr() as *mut i32) == (&mut a as *mut i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_3();
    test_4();
    test_6();
    test_7();
    test_8();
    test_9();
    test_10();
    test_11();
    test_12();
    test_13();
    return 0;
}
pub unsafe fn pair_construct_2(
    __return: *mut (std_unique_ptr_int__std_default_delete_int__, i32),
    first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    second: RvalueRef<i32>,
) {
    let first = (first.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    let second = (second.as_ptr() as *mut i32);
    {
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*__return).0,
            RvalueRef::bind(first),
        );
        (&raw mut (*__return).1).write((*second));
    };
    return;
}
pub unsafe fn pair_construct_5(
    __return: *mut (i32, std_unique_ptr_int__std_default_delete_int__),
    first: RvalueRef<i32>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = (first.as_ptr() as *mut i32);
    let second = (second.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    {
        (&raw mut (*__return).0).write((*first));
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*__return).1,
            RvalueRef::bind(second),
        );
    };
    return;
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl AssignableFrom<RvalueRef<Self>> for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: RvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = (lhs.as_ptr() as *mut Self);
        let rhs = (rhs.as_ptr() as *mut Self);
        LvalueRef::bind(&mut (*((assign!((*lhs) = RvalueRef((*rhs)))).as_ptr() as *mut Self)))
    }
}
impl Constructor<()> for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(__return);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
