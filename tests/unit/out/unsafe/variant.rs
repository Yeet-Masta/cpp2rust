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
pub unsafe fn __invoke_0(f: RvalueRef<Area>, args: LvalueRef<Circle>) -> f64 {
    let f = (f.as_ptr() as *mut Area);
    let args = (args.as_ptr() as *mut Circle);
    {
        return Area::operator_call_1(LvalueRef::bind(&raw const (*f)), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<i32>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
    let args = (args.as_ptr() as *mut i32);
    {
        (*f).__base.call((*args));
        return;
    }
}
pub unsafe fn __invoke_2(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut i32);
    {
        (*f).spec::<fn(LvalueRef<i32>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_3(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<i32>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
    let args = (args.as_ptr() as *mut i32);
    {
        (*f).__base.call((*args));
        return;
    }
}
pub unsafe fn __invoke_4(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut Circle);
    let args_2 = (args_2.as_ptr() as *mut Circle);
    {
        return ({
            let _a: *const Circle = args_1;
            let _b: *const Circle = args_2;
            (*f).spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Circle>>) -> i32>(0)
                .call(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(f: RvalueRef<Area>, args: LvalueRef<Sq>) -> f64 {
    let f = (f.as_ptr() as *mut Area);
    let args = (args.as_ptr() as *mut Sq);
    {
        return Area::operator_call_2(LvalueRef::bind(&raw const (*f)), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<f64>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
    let args = (args.as_ptr() as *mut f64);
    {
        (*f).__base_2.call((*args));
        return;
    }
}
pub unsafe fn __invoke_7(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        (*f).__base_1.call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_8(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut f64);
    {
        (*f).spec::<fn(LvalueRef<f64>)>(1)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Vec<libc::c_char>>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        (*f).spec::<fn(LvalueRef<Vec<libc::c_char>>)>(2)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_10(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<f64>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
    let args = (args.as_ptr() as *mut f64);
    {
        (*f).__base_2.call((*args));
        return;
    }
}
pub unsafe fn __invoke_11(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        (*f).__base_1.call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_12(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut Sq);
    let args_2 = (args_2.as_ptr() as *mut Sq);
    {
        return ({
            let _a: *const Sq = args_1;
            let _b: *const Sq = args_2;
            (*f).spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Sq>>) -> i32>(1)
                .call(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut Sq);
    let args_2 = (args_2.as_ptr() as *mut Circle);
    {
        return (*f)
            .spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Circle>>) -> i32>(2)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_14(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut Circle);
    let args_2 = (args_2.as_ptr() as *mut Sq);
    {
        return (*f)
            .spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Sq>>) -> i32>(3)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut variant_npos_15: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: u8,
}
impl std_variant_Circle__Sq_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<Circle>) {
        let value = (value.as_ptr() as *mut Circle);
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Circle__Sq_>::default());
        (&raw mut (*this).index_).write((0_u64 as usize));
        (*((__cpp2rust_alternative_16(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut Circle)) = (Box::leak(Box::new((*value))) as *mut Circle);
    }
}
impl std_variant_Circle__Sq_ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<Sq>) {
        let value = (value.as_ptr() as *mut Sq);
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Circle__Sq_>::default());
        (&raw mut (*this).index_).write((1_u64 as usize));
        (*((__cpp2rust_alternative_17(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut Sq)) = (Box::leak(Box::new((*value))) as *mut Sq);
    }
}
static mut __copies_18: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __moves_21: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_24: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_27: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_variant_Circle__Sq_ {
    pub __all: std___cpp2rust_alternatives_0__Circle__Sq_,
    index_: usize,
}
impl std_variant_Circle__Sq_ {
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_variant_Circle__Sq_>) {
        let other = (other.as_ptr() as *mut std_variant_Circle__Sq_);
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__Circle__Sq_>::default());
        (&raw mut (*this).index_).write((*other).index_);
        std_variant_Circle__Sq_::__move_22_0(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_variant_Circle__Sq_);
        return (((*this).index_) == (18446744073709551615 as usize));
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_variant_Circle__Sq_);
        return (*this).index_;
    }
    unsafe fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_Circle__Sq_);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p = (*((__cpp2rust_alternative_16(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut *mut Circle));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_16(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut Circle)) = std::ptr::null_mut();
            } else {
                std_variant_Circle__Sq_::__destroy_20_1(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_Circle__Sq_);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p =
                        (*((__cpp2rust_alternative_17(LvalueRef::bind(&mut (*this).__all.__base)))
                            .as_ptr() as *mut *mut Sq));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_17(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut Sq)) = std::ptr::null_mut();
            } else {
                std_variant_Circle__Sq_::__destroy_20_2(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_Circle__Sq_);
        {}
    }
    unsafe fn __move_22_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_Circle__Sq_>) {
        let this = (this.as_ptr() as *mut std_variant_Circle__Sq_);
        let other = (other.as_ptr() as *mut std_variant_Circle__Sq_);
        {
            if (((*other).index_) == (0_u64 as usize)) {
                (*((__cpp2rust_alternative_16(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut Circle)) = (Box::leak(Box::new(
                    (*(*((__cpp2rust_alternative_16(LvalueRef::bind(&mut (*other).__all))).as_ptr()
                        as *mut *mut Circle))),
                )) as *mut Circle);
            } else {
                std_variant_Circle__Sq_::__move_22_1(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __move_22_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_Circle__Sq_>) {
        let this = (this.as_ptr() as *mut std_variant_Circle__Sq_);
        let other = (other.as_ptr() as *mut std_variant_Circle__Sq_);
        {
            if (((*other).index_) == (1_u64 as usize)) {
                (*((__cpp2rust_alternative_17(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut Sq)) = (Box::leak(Box::new(
                    (*(*((__cpp2rust_alternative_17(LvalueRef::bind(&mut (*other).__all.__base)))
                        .as_ptr() as *mut *mut Sq))),
                )) as *mut Sq);
            } else {
                std_variant_Circle__Sq_::__move_22_2(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __move_22_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_Circle__Sq_>) {
        let this = (this.as_ptr() as *mut std_variant_Circle__Sq_);
        let other = (other.as_ptr() as *mut std_variant_Circle__Sq_);
        {}
    }
}
impl Destructible for std_variant_Circle__Sq_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_Circle__Sq_);
        std_variant_Circle__Sq_::__destroy_20_0(LvalueRef::bind(this));
    }
}
impl std_variant_int__std_basic_string_char___double_ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).__all).write(
            <std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>::default(),
        );
        (&raw mut (*this).index_).write(0_usize);
        (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut i32)) = (Box::leak(Box::new(0_i32)) as *mut i32);
    }
}
static mut __copies_31: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __moves_35: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __copy_assigns_39: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __move_assigns_43: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_variant_int__std_basic_string_char___double_ {
    pub __all: std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
    index_: usize,
}
impl std_variant_int__std_basic_string_char___double_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let other = (other.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
        (&raw mut (*this).__all).write(
            <std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>::default(),
        );
        (&raw mut (*this).index_).write((*other).index_);
        std_variant_int__std_basic_string_char___double_::__copy_21_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        (&raw mut (*this).__all).write(
            <std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>::default(),
        );
        (&raw mut (*this).index_).write((*other).index_);
        std_variant_int__std_basic_string_char___double_::__move_22_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
        return (((*this).index_) == (18446744073709551615 as usize));
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
        return (*this).index_;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        if (((*this).index_) == ((*other).index_)) {
            std_variant_int__std_basic_string_char___double_::__swap_26_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            object!(
                moved,
                std_variant_int__std_basic_string_char___double_::constructor_3(RvalueRef::bind(
                    other
                ))
            );
            std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                &raw mut (*other),
            ));
            std_variant_int__std_basic_string_char___double_::__move_22_0(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
            (*other).index_ = (*this).index_;
            std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(this));
            std_variant_int__std_basic_string_char___double_::__move_22_0(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut moved),
            );
            (*this).index_ = moved.index_;
        }
    }
    pub unsafe fn operator_assign_12_const_char__ref_arr6arr_0_1_0(
        this: LvalueRef<Self>,
        value: *const [libc::c_char; 6],
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        if (((*this).index_) == (1_u64 as usize)) {
            match (
                ((*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut Vec<libc::c_char>)) as *mut Vec<libc::c_char>),
                { (*value).as_ptr() },
            ) {
                (__tmp_0, mut __tmp_1) => {
                    let mut __s =
                        ::std::slice::from_raw_parts((__tmp_1), libc::strlen((__tmp_1))).to_vec();
                    __s.push(0);
                    (*__tmp_0) = __s;
                }
            };
        } else {
            {
                temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_2 = {
                            let mut __tmp_3 = { (*value).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_3),
                                (0..).take_while(|&i| *(__tmp_3).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    );
                    std_variant_int__std_basic_string_char___double_::emplace_13_1_class_std_basic_string_char__0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut __tmp_2 ) , )
                })
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_12_double_0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let value = (value.as_ptr() as *mut f64);
        if (((*this).index_) == (2_u64 as usize)) {
            (*(*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__all.__base.__base)))
                .as_ptr() as *mut *mut f64))) = (*value);
        } else {
            std_variant_int__std_basic_string_char___double_::emplace_13_2_double_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_12_int_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let value = (value.as_ptr() as *mut i32);
        if (((*this).index_) == (0_u64 as usize)) {
            (*(*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                as *mut *mut i32))) = (*value);
        } else {
            std_variant_int__std_basic_string_char___double_::emplace_13_0_int_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_13_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(this));
        (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut Vec<libc::c_char>)) =
            (Box::leak(Box::new(std::mem::replace((&mut (*args)), vec![0])))
                as *mut Vec<libc::c_char>);
        (*this).index_ = (1_u64 as usize);
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base)))
                .as_ptr() as *mut *mut Vec<libc::c_char>))),
        );
    }
    pub unsafe fn emplace_13_2_double_0(
        this: LvalueRef<Self>,
        args: RvalueRef<f64>,
    ) -> LvalueRef<f64> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let args = (args.as_ptr() as *mut f64);
        std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(this));
        (*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__all.__base.__base))).as_ptr()
            as *mut *mut f64)) = (Box::leak(Box::new((*args))) as *mut f64);
        (*this).index_ = (2_u64 as usize);
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__all.__base.__base)))
                .as_ptr() as *mut *mut f64))),
        );
    }
    pub unsafe fn emplace_13_0_int_0(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let args = (args.as_ptr() as *mut i32);
        std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(this));
        (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut i32)) = (Box::leak(Box::new((*args))) as *mut i32);
        (*this).index_ = (0_u64 as usize);
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                as *mut *mut i32))),
        );
    }
    pub unsafe fn emplace_13_1_int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<libc::c_char>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let args_0 = (args_0.as_ptr() as *mut i32);
        let args_1 = (args_1.as_ptr() as *mut libc::c_char);
        std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(this));
        (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut Vec<libc::c_char>)) = (Box::leak(Box::new(
            vec![(*args_1); ((*args_0) as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        )) as *mut Vec<libc::c_char>);
        (*this).index_ = (1_u64 as usize);
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base)))
                .as_ptr() as *mut *mut Vec<libc::c_char>))),
        );
    }
    pub unsafe fn emplace_15_class_std_basic_string_char__int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<libc::c_char>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let args_0 = (args_0.as_ptr() as *mut i32);
        let args_1 = (args_1.as_ptr() as *mut libc::c_char);
        return LvalueRef::bind(
            ((std_variant_int__std_basic_string_char___double_::emplace_13_1_int_char_0(
                LvalueRef::bind(this),
                RvalueRef::bind(args_0),
                RvalueRef::bind(args_1),
            ))
            .as_ptr() as *mut Vec<libc::c_char>),
        );
    }
    unsafe fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p = (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut *mut i32));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = std::ptr::null_mut();
            } else {
                std_variant_int__std_basic_string_char___double_::__destroy_20_1(LvalueRef::bind(
                    this,
                ));
            }
        }
    }
    unsafe fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p =
                        (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base)))
                            .as_ptr() as *mut *mut Vec<libc::c_char>));
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut Vec<libc::c_char>)) = std::ptr::null_mut();
            } else {
                std_variant_int__std_basic_string_char___double_::__destroy_20_2(LvalueRef::bind(
                    this,
                ));
            }
        }
    }
    unsafe fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*this).index_) == (2_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p = (*((__cpp2rust_alternative_48(LvalueRef::bind(
                        &mut (*this).__all.__base.__base,
                    )))
                    .as_ptr() as *mut *mut f64));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__all.__base.__base)))
                    .as_ptr() as *mut *mut f64)) = std::ptr::null_mut();
            } else {
                std_variant_int__std_basic_string_char___double_::__destroy_20_3(LvalueRef::bind(
                    this,
                ));
            }
        }
    }
    unsafe fn __destroy_20_3(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {}
    }
    unsafe fn __copy_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
        {
            if (((*other).index_) == (0_u64 as usize)) {
                (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = (Box::leak(Box::new(
                    (*__cpp2rust_alternative_49(LvalueRef::bind(&(*other).__all))),
                )) as *mut i32);
            } else {
                std_variant_int__std_basic_string_char___double_::__copy_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
        {
            if (((*other).index_) == (1_u64 as usize)) {
                (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut Vec<libc::c_char>)) = (Box::leak(Box::new(
                    (*__cpp2rust_alternative_50(LvalueRef::bind(&(*other).__all.__base))).clone(),
                ))
                    as *mut Vec<libc::c_char>);
            } else {
                std_variant_int__std_basic_string_char___double_::__copy_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
        {
            if (((*other).index_) == (2_u64 as usize)) {
                (*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__all.__base.__base)))
                    .as_ptr() as *mut *mut f64)) = (Box::leak(Box::new(
                    (*__cpp2rust_alternative_51(LvalueRef::bind(&(*other).__all.__base.__base))),
                )) as *mut f64);
            } else {
                std_variant_int__std_basic_string_char___double_::__copy_21_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
        {}
    }
    unsafe fn __move_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*other).index_) == (0_u64 as usize)) {
                (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = (Box::leak(Box::new(
                    (*(*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*other).__all))).as_ptr()
                        as *mut *mut i32))),
                )) as *mut i32);
            } else {
                std_variant_int__std_basic_string_char___double_::__move_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*other).index_) == (1_u64 as usize)) {
                (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut Vec<libc::c_char>)) = (Box::leak(Box::new(std::mem::replace(
                    (&mut (*(*((__cpp2rust_alternative_47(LvalueRef::bind(
                        &mut (*other).__all.__base,
                    )))
                    .as_ptr() as *mut *mut Vec<libc::c_char>)))),
                    vec![0],
                )))
                    as *mut Vec<libc::c_char>);
            } else {
                std_variant_int__std_basic_string_char___double_::__move_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*other).index_) == (2_u64 as usize)) {
                (*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__all.__base.__base)))
                    .as_ptr() as *mut *mut f64)) = (Box::leak(Box::new(
                    (*(*((__cpp2rust_alternative_48(LvalueRef::bind(
                        &mut (*other).__all.__base.__base,
                    )))
                    .as_ptr() as *mut *mut f64))),
                )) as *mut f64);
            } else {
                std_variant_int__std_basic_string_char___double_::__move_22_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_22_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {}
    }
    unsafe fn __swap_26_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                swap(
                    (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut *mut i32))
                        .bind_lvalue(),
                    (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*other).__all))).as_ptr()
                        as *mut *mut i32))
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__swap_26_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_26_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                swap(
                    (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*this).__all.__base)))
                        .as_ptr() as *mut *mut Vec<libc::c_char>))
                        .bind_lvalue(),
                    (*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*other).__all.__base)))
                        .as_ptr() as *mut *mut Vec<libc::c_char>))
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__swap_26_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_26_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if (((*this).index_) == (2_u64 as usize)) {
                swap(
                    (*((__cpp2rust_alternative_48(LvalueRef::bind(
                        &mut (*this).__all.__base.__base,
                    )))
                    .as_ptr() as *mut *mut f64))
                        .bind_lvalue(),
                    (*((__cpp2rust_alternative_48(LvalueRef::bind(
                        &mut (*other).__all.__base.__base,
                    )))
                    .as_ptr() as *mut *mut f64))
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__swap_26_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_26_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        let other = (other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {}
    }
}
impl Destructible for std_variant_int__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(this));
    }
}
impl std_variant_std_monostate__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).__all)
            .write(<std___cpp2rust_alternatives_0__std_monostate__int_>::default());
        (&raw mut (*this).index_).write(0_usize);
        (*((__cpp2rust_alternative_52(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut std_monostate)) =
            (Box::leak(Box::<std_monostate>::new(<std_monostate>::default()))
                as *mut std_monostate);
    }
}
static mut __copies_53: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __moves_55: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_57: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_59: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_variant_std_monostate__int_ {
    pub __all: std___cpp2rust_alternatives_0__std_monostate__int_,
    index_: usize,
}
impl std_variant_std_monostate__int_ {
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_variant_std_monostate__int_);
        return (*this).index_;
    }
    pub unsafe fn operator_assign_12_int_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_std_monostate__int_> {
        let this = (this.as_ptr() as *mut std_variant_std_monostate__int_);
        let value = (value.as_ptr() as *mut i32);
        if (((*this).index_) == (1_u64 as usize)) {
            (*(*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                as *mut *mut i32))) = (*value);
        } else {
            std_variant_std_monostate__int_::emplace_13_1_int_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_13_1_int_0(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_variant_std_monostate__int_);
        let args = (args.as_ptr() as *mut i32);
        std_variant_std_monostate__int_::__destroy_20_0(LvalueRef::bind(this));
        (*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut i32)) = (Box::leak(Box::new((*args))) as *mut i32);
        (*this).index_ = (1_u64 as usize);
        return LvalueRef::bind(
            &mut (*(*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__all.__base)))
                .as_ptr() as *mut *mut i32))),
        );
    }
    unsafe fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_std_monostate__int_);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p = (*((__cpp2rust_alternative_52(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut *mut std_monostate));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_52(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut std_monostate)) = std::ptr::null_mut();
            } else {
                std_variant_std_monostate__int_::__destroy_20_1(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_std_monostate__int_);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p =
                        (*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__all.__base)))
                            .as_ptr() as *mut *mut i32));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut i32)) = std::ptr::null_mut();
            } else {
                std_variant_std_monostate__int_::__destroy_20_2(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_std_monostate__int_);
        {}
    }
}
impl Destructible for std_variant_std_monostate__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_std_monostate__int_);
        std_variant_std_monostate__int_::__destroy_20_0(LvalueRef::bind(this));
    }
}
pub static mut variant_size_v_62: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { ((3 as u64) as usize) });
pub static mut variant_size_v_64: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { ((2 as u64) as usize) });
pub static mut __cpp2rust_count_66: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe {
        ((false as usize) as usize).wrapping_add(
            (((true as usize) as usize)
                .wrapping_add((((false as usize) as usize).wrapping_add(0_usize) as usize))
                as usize),
        )
    });
pub static mut __cpp2rust_count_70: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe {
        ((false as usize) as usize).wrapping_add(
            (((false as usize) as usize)
                .wrapping_add((((true as usize) as usize).wrapping_add(0_usize) as usize))
                as usize),
        )
    });
pub unsafe fn __cpp2rust_index_among_74() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_75() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_76() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_76() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_77() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_77() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_78() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_79() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_79() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
    pub __base: std___cpp2rust_alternatives_1__std_basic_string_char___double_,
    pub value: *mut i32,
}
impl Upcast<std___cpp2rust_alternatives_1__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_1__std_basic_string_char___double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
            __base
        ) as *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_)
    }
}
impl Upcast<std___cpp2rust_alternatives_2__double_>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_alternatives_2__double_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_2__double_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_2__double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2__double_,
    ) -> *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
            __base.__base
        ) as *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_)
    }
}
impl Upcast<std___cpp2rust_alternatives_3_>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_alternatives_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_alternatives_3_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_3_,
    ) -> *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
            __base.__base.__base
        ) as *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_)
    }
}
impl std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
                __base: <std___cpp2rust_alternatives_1__std_basic_string_char___double_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
    pub __base: std___cpp2rust_alternatives_2__double_,
    pub value: *mut Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_alternatives_2__double_>
    for std___cpp2rust_alternatives_1__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_alternatives_2__double_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_2__double_)
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_2__double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2__double_,
    ) -> *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_1__std_basic_string_char___double_,
            __base
        ) as *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_)
    }
}
impl Upcast<std___cpp2rust_alternatives_3_>
    for std___cpp2rust_alternatives_1__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_alternatives_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_3_)
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_3_,
    ) -> *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_1__std_basic_string_char___double_,
            __base.__base
        ) as *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_)
    }
}
impl std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
                __base: <std___cpp2rust_alternatives_2__double_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_2__double_ {
    pub __base: std___cpp2rust_alternatives_3_,
    pub value: *mut f64,
}
impl Upcast<std___cpp2rust_alternatives_3_> for std___cpp2rust_alternatives_2__double_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_2__double_,
    ) -> *mut std___cpp2rust_alternatives_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_3_)
    }
}
impl Downcast<std___cpp2rust_alternatives_2__double_> for std___cpp2rust_alternatives_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_3_,
    ) -> *mut std___cpp2rust_alternatives_2__double_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_2__double_, __base)
            as *mut std___cpp2rust_alternatives_2__double_)
    }
}
impl std___cpp2rust_alternatives_2__double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2__double_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_2__double_ {
                __base: <std___cpp2rust_alternatives_3_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_3_ {
    __empty: u8,
}
impl std___cpp2rust_alternatives_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_3_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_alternatives_3_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__Circle__Sq_ {
    pub __base: std___cpp2rust_alternatives_1__Sq_,
    pub value: *mut Circle,
}
impl Upcast<std___cpp2rust_alternatives_1__Sq_> for std___cpp2rust_alternatives_0__Circle__Sq_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__Circle__Sq_,
    ) -> *mut std___cpp2rust_alternatives_1__Sq_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_1__Sq_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__Circle__Sq_> for std___cpp2rust_alternatives_1__Sq_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_1__Sq_,
    ) -> *mut std___cpp2rust_alternatives_0__Circle__Sq_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_0__Circle__Sq_, __base)
            as *mut std___cpp2rust_alternatives_0__Circle__Sq_)
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__Circle__Sq_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__Circle__Sq_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__Circle__Sq_> for std___cpp2rust_alternatives_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_0__Circle__Sq_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__Circle__Sq_,
            __base.__base
        ) as *mut std___cpp2rust_alternatives_0__Circle__Sq_)
    }
}
impl std___cpp2rust_alternatives_0__Circle__Sq_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__Circle__Sq_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_0__Circle__Sq_ {
                __base: <std___cpp2rust_alternatives_1__Sq_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__Sq_ {
    pub __base: std___cpp2rust_alternatives_2_,
    pub value: *mut Sq,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__Sq_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_1__Sq_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_1__Sq_> for std___cpp2rust_alternatives_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_1__Sq_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_1__Sq_, __base)
            as *mut std___cpp2rust_alternatives_1__Sq_)
    }
}
impl std___cpp2rust_alternatives_1__Sq_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__Sq_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_1__Sq_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_2_ {
    __empty: u8,
}
impl std___cpp2rust_alternatives_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_alternatives_2_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__std_monostate__int_ {
    pub __base: std___cpp2rust_alternatives_1__int_,
    pub value: *mut std_monostate,
}
impl Upcast<std___cpp2rust_alternatives_1__int_>
    for std___cpp2rust_alternatives_0__std_monostate__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__std_monostate__int_,
    ) -> *mut std___cpp2rust_alternatives_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_1__int_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_monostate__int_>
    for std___cpp2rust_alternatives_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_1__int_,
    ) -> *mut std___cpp2rust_alternatives_0__std_monostate__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__std_monostate__int_,
            __base
        ) as *mut std___cpp2rust_alternatives_0__std_monostate__int_)
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__std_monostate__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__std_monostate__int_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_monostate__int_>
    for std___cpp2rust_alternatives_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_0__std_monostate__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__std_monostate__int_,
            __base.__base
        ) as *mut std___cpp2rust_alternatives_0__std_monostate__int_)
    }
}
impl std___cpp2rust_alternatives_0__std_monostate__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__std_monostate__int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_0__std_monostate__int_ {
                __base: <std___cpp2rust_alternatives_1__int_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__int_ {
    pub __base: std___cpp2rust_alternatives_2_,
    pub value: *mut i32,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_1__int_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_1__int_> for std___cpp2rust_alternatives_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_1__int_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_1__int_, __base)
            as *mut std___cpp2rust_alternatives_1__int_)
    }
}
impl std___cpp2rust_alternatives_1__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_1__int_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn __cpp2rust_alternative_30(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>,
) -> LvalueRef<*mut i32> {
    let all =
        (all.as_ptr() as *mut std___cpp2rust_alternatives_0__int__std_basic_string_char___double_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_47(
    all: LvalueRef<std___cpp2rust_alternatives_1__std_basic_string_char___double_>,
) -> LvalueRef<*mut Vec<libc::c_char>> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_1__std_basic_string_char___double_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_48(
    all: LvalueRef<std___cpp2rust_alternatives_2__double_>,
) -> LvalueRef<*mut f64> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_2__double_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_16(
    all: LvalueRef<std___cpp2rust_alternatives_0__Circle__Sq_>,
) -> LvalueRef<*mut Circle> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_0__Circle__Sq_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_17(
    all: LvalueRef<std___cpp2rust_alternatives_1__Sq_>,
) -> LvalueRef<*mut Sq> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_1__Sq_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_52(
    all: LvalueRef<std___cpp2rust_alternatives_0__std_monostate__int_>,
) -> LvalueRef<*mut std_monostate> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_0__std_monostate__int_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_61(
    all: LvalueRef<std___cpp2rust_alternatives_1__int_>,
) -> LvalueRef<*mut i32> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_1__int_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_49(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>>,
) -> *mut i32 {
    let all = (all.as_ptr()
        as *const std___cpp2rust_alternatives_0__int__std_basic_string_char___double_);
    return (*all).value;
}
pub unsafe fn __cpp2rust_alternative_50(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__std_basic_string_char___double_>>,
) -> *mut Vec<libc::c_char> {
    let all =
        (all.as_ptr() as *const std___cpp2rust_alternatives_1__std_basic_string_char___double_);
    return (*all).value;
}
pub unsafe fn __cpp2rust_alternative_51(
    all: LvalueRef<Const<std___cpp2rust_alternatives_2__double_>>,
) -> *mut f64 {
    let all = (all.as_ptr() as *const std___cpp2rust_alternatives_2__double_);
    return (*all).value;
}
impl std_variant_Circle__Sq_ {}
impl std_variant_Circle__Sq_ {}
impl std_variant_int__std_basic_string_char___double_ {}
impl std_variant_std_monostate__int_ {}
pub unsafe fn holds_alternative_80(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let v = (v.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    const _: () = assert!(true, "__cpp2rust_count<T, Ts...> == 1");;
    return ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) == (__cpp2rust_index_among_75()));
}
pub unsafe fn get_81(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (1_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_47(LvalueRef::bind(&mut (*v).__all.__base))).as_ptr()
            as *mut *mut Vec<libc::c_char>))),
    );
}
pub unsafe fn get_82(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Circle> {
    let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
    if ((std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_16(LvalueRef::bind(&mut (*v).__all))).as_ptr()
            as *mut *mut Circle))),
    );
}
pub unsafe fn get_83(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (0_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*v).__all))).as_ptr()
            as *mut *mut i32))),
    );
}
pub unsafe fn get_84(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (2_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*v).__all.__base.__base)))
            .as_ptr() as *mut *mut f64))),
    );
}
pub unsafe fn get_85(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Sq> {
    let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
    if ((std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_17(LvalueRef::bind(&mut (*v).__all.__base))).as_ptr()
            as *mut *mut Sq))),
    );
}
pub unsafe fn get_86(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let v = (v.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (1_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(&(*__cpp2rust_alternative_50(LvalueRef::bind(&(*v).__all.__base))));
}
pub unsafe fn get_87(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let v = (v.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (0_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(&(*__cpp2rust_alternative_49(LvalueRef::bind(&(*v).__all))));
}
pub unsafe fn get_88(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let v = (v.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (2_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        &(*__cpp2rust_alternative_51(LvalueRef::bind(&(*v).__all.__base.__base))),
    );
}
pub unsafe fn get_89(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    return LvalueRef::bind(((get_83(LvalueRef::bind(v))).as_ptr() as *mut i32));
}
pub unsafe fn get_90(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    return LvalueRef::bind(((get_84(LvalueRef::bind(v))).as_ptr() as *mut f64));
}
pub unsafe fn get_91(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    return LvalueRef::bind(((get_81(LvalueRef::bind(v))).as_ptr() as *mut Vec<libc::c_char>));
}
pub unsafe fn get_if_92(mut v: *mut std_variant_int__std_basic_string_char___double_) -> *mut i32 {
    return if !((v).is_null()) {
        (*((__cpp2rust_alternative_30(LvalueRef::bind(&mut (*v).__all))).as_ptr() as *mut *mut i32))
    } else {
        std::ptr::null_mut()
    };
}
pub unsafe fn get_if_93(mut v: *mut std_variant_int__std_basic_string_char___double_) -> *mut i32 {
    return get_if_92(v);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_double__1_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_double__1_ {
    pub unsafe fn visit_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut Area);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        return std___cpp2rust_visitor_double__1_::visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
    }
    pub unsafe fn visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut Area);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        {
            if ((std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize))
            {
                return std___cpp2rust_visitor_double__1_::visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
            }
        }
        return std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Circle_ref(
            RvalueRef::bind(f),
            LvalueRef::bind(((get_82(LvalueRef::bind(v))).as_ptr() as *mut Circle)),
        );
    }
    pub unsafe fn visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut Area);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        {}
        return std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Sq_ref(
            RvalueRef::bind(f),
            LvalueRef::bind(((get_85(LvalueRef::bind(v))).as_ptr() as *mut Sq)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_double__0_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_double__0_ {
    pub unsafe fn visit_1_struct_Area_struct_Circle_ref(
        f: RvalueRef<Area>,
        args: LvalueRef<Circle>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut Area);
        let args = (args.as_ptr() as *mut Circle);
        {
            return __invoke_0(RvalueRef::bind(f), LvalueRef::bind(args));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_struct_Area_struct_Sq_ref(
        f: RvalueRef<Area>,
        args: LvalueRef<Sq>,
    ) -> f64 {
        let f = (f.as_ptr() as *mut Area);
        let args = (args.as_ptr() as *mut Sq);
        {
            return __invoke_5(RvalueRef::bind(f), LvalueRef::bind(args));
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_void__1_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_void__1_ {
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize))
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_83 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32 ) ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize))
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_81 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {}
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_84 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut f64 ) ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize))
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
            RvalueRef::bind(f),
            LvalueRef::bind(((get_83(LvalueRef::bind(v))).as_ptr() as *mut i32)),
        );
        return;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize))
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_81 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {}
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__double_ref(
            RvalueRef::bind(f),
            LvalueRef::bind(((get_84(LvalueRef::bind(v))).as_ptr() as *mut f64)),
        );
        return;
    }
    pub unsafe fn visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize))
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_83 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32 ) ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {
            if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize))
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_81 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
        let v = (v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
        {}
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_84 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut f64 ) ) , ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_void__0_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_void__0_ {
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
        let args = (args.as_ptr() as *mut i32);
        {
            __invoke_1(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        {
            __invoke_7(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
        let args = (args.as_ptr() as *mut f64);
        {
            __invoke_6(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args = (args.as_ptr() as *mut i32);
        {
            __invoke_2(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        {
            __invoke_9(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args = (args.as_ptr() as *mut f64);
        {
            __invoke_8(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
        let args = (args.as_ptr() as *mut i32);
        {
            __invoke_3(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        {
            __invoke_11(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
        let args = (args.as_ptr() as *mut f64);
        {
            __invoke_10(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__2_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_int__2_ {
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut std_variant_Circle__Sq_);
        return ({
            let _v: *mut std_variant_Circle__Sq_ = v;
            let _rest: *mut std_variant_Circle__Sq_ = rest;
            std___cpp2rust_visitor_int__2_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
        });
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut std_variant_Circle__Sq_);
        {
            if ((std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize))
            {
                return ({
                    let _v: *mut std_variant_Circle__Sq_ = v;
                    let _rest: *mut std_variant_Circle__Sq_ = rest;
                    std___cpp2rust_visitor_int__2_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
                });
            }
        }
        return ({
            let _v: *mut std_variant_Circle__Sq_ = rest;
            let _rest: *mut Circle = ((get_82(LvalueRef::bind(v))).as_ptr() as *mut Circle);
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
        });
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut std_variant_Circle__Sq_);
        {}
        return ({
            let _v: *mut std_variant_Circle__Sq_ = rest;
            let _rest: *mut Sq = ((get_85(LvalueRef::bind(v))).as_ptr() as *mut Sq);
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__1_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_int__1_ {
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut Circle);
        return std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut Sq);
        return std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut Sq);
        {
            if ((std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize))
            {
                return std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind ( ((get_82 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Circle ) ) , ) ;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut Sq);
        {}
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind ( ((get_85 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Sq ) ) , ) ;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut Circle);
        {
            if ((std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize))
            {
                return std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind ( ((get_82 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Circle ) ) , ) ;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_Circle__Sq_);
        let rest = (rest.as_ptr() as *mut Circle);
        {}
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind ( ((get_85 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Sq ) ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__0_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_int__0_ {
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Circle>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args_1 = (args_1.as_ptr() as *mut Sq);
        let args_2 = (args_2.as_ptr() as *mut Circle);
        {
            return __invoke_13(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Sq>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args_1 = (args_1.as_ptr() as *mut Sq);
        let args_2 = (args_2.as_ptr() as *mut Sq);
        {
            return ({
                let _args_1: *mut Sq = args_1;
                let _args_2: *mut Sq = args_2;
                __invoke_12(
                    RvalueRef::bind(f),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Circle>,
        args_2: LvalueRef<Circle>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args_1 = (args_1.as_ptr() as *mut Circle);
        let args_2 = (args_2.as_ptr() as *mut Circle);
        {
            return ({
                let _args_1: *mut Circle = args_1;
                let _args_2: *mut Circle = args_2;
                __invoke_4(
                    RvalueRef::bind(f),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Circle>,
        args_2: LvalueRef<Sq>,
    ) -> i32 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args_1 = (args_1.as_ptr() as *mut Circle);
        let args_2 = (args_2.as_ptr() as *mut Sq);
        {
            return __invoke_14(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn visit_94(f: RvalueRef<Area>, variants: LvalueRef<std_variant_Circle__Sq_>) -> f64 {
    let f = (f.as_ptr() as *mut Area);
    let variants = (variants.as_ptr() as *mut std_variant_Circle__Sq_);
    if (std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(&raw const (*variants))))
        || (false)
    {
        std::process::abort();
    }
    return std___cpp2rust_visitor_double__1_::visit_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
}
pub unsafe fn visit_95(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ );
    let variants = (variants.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    if (std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants),
    ))) || (false)
    {
        std::process::abort();
    }
    std___cpp2rust_visitor_void__1_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn visit_96(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let variants = (variants.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    if (std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants),
    ))) || (false)
    {
        std::process::abort();
    }
    std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn visit_97(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f = (f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ );
    let variants = (variants.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    if (std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants),
    ))) || (false)
    {
        std::process::abort();
    }
    std___cpp2rust_visitor_void__1_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn visit_98(
    f: RvalueRef<FnPtr<Generic>>,
    variants_1: LvalueRef<std_variant_Circle__Sq_>,
    variants_2: LvalueRef<std_variant_Circle__Sq_>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let variants_1 = (variants_1.as_ptr() as *mut std_variant_Circle__Sq_);
    let variants_2 = (variants_2.as_ptr() as *mut std_variant_Circle__Sq_);
    if (std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(&raw const (*variants_1))))
        || ((std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(
            &raw const (*variants_2),
        ))) || (false))
    {
        std::process::abort();
    }
    return ({
        let _v: *mut std_variant_Circle__Sq_ = variants_1;
        let _rest: *mut std_variant_Circle__Sq_ = variants_2;
        std___cpp2rust_visitor_int__2_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
    });
}
pub unsafe fn __cpp2rust_variant_equal_99(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    {
        if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (0_u64 as usize))
        {
            return __cpp2rust_variant_equal_100(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return ((*((get_87(LvalueRef::bind(a))).as_ptr() as *const i32))
        == (*((get_87(LvalueRef::bind(b))).as_ptr() as *const i32)));
}
pub unsafe fn __cpp2rust_variant_equal_100(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    {
        if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (1_u64 as usize))
        {
            return __cpp2rust_variant_equal_101(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (&(*((get_86(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
        == (&(*((get_86(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)));
}
pub unsafe fn __cpp2rust_variant_equal_101(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    {}
    return ((*((get_88(LvalueRef::bind(a))).as_ptr() as *const f64))
        == (*((get_88(LvalueRef::bind(b))).as_ptr() as *const f64)));
}
pub unsafe fn __cpp2rust_variant_less_102(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    {
        if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (0_u64 as usize))
        {
            return __cpp2rust_variant_less_103(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return ((*((get_87(LvalueRef::bind(a))).as_ptr() as *const i32))
        < (*((get_87(LvalueRef::bind(b))).as_ptr() as *const i32)));
}
pub unsafe fn __cpp2rust_variant_less_103(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    {
        if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (1_u64 as usize))
        {
            return __cpp2rust_variant_less_104(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_86(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
        .compare_chars(
            (*((get_86(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
        )
        .is_lt();
}
pub unsafe fn __cpp2rust_variant_less_104(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    {}
    return ((*((get_88(LvalueRef::bind(a))).as_ptr() as *const f64))
        < (*((get_88(LvalueRef::bind(b))).as_ptr() as *const f64)));
}
pub unsafe fn operator_eq_105(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*b),
        ))))
    {
        return false;
    }
    return (std_variant_int__std_basic_string_char___double_::valueless_by_exception(
        LvalueRef::bind(&raw const (*a)),
    )) || (__cpp2rust_variant_equal_99(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_lt_106(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *const std_variant_int__std_basic_string_char___double_);
    if ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*b),
        ))))
    {
        return (((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        )))
        .wrapping_add(1_usize))
            < ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*b),
            )))
            .wrapping_add(1_usize)));
    }
    return (!(std_variant_int__std_basic_string_char___double_::valueless_by_exception(
        LvalueRef::bind(&raw const (*a)),
    ))) && (__cpp2rust_variant_less_102(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn swap_107(
    a: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    b: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let a = (a.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    let b = (b.as_ptr() as *mut std_variant_int__std_basic_string_char___double_);
    std_variant_int__std_basic_string_char___double_::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__
{
    pub __base: FnPtr<fn(i32)>,
    pub __base_1: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>,
    pub __base_2: FnPtr<fn(f64)>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__
{
    pub __base: FnPtr<fn(i32)>,
    pub __base_1: FnPtr<fn(LvalueRef<Vec<libc::c_char>>)>,
    pub __base_2: FnPtr<fn(f64)>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Circle {
    pub r: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Sq {
    pub s: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Area {
    __empty: u8,
}
impl Area {
    pub unsafe fn operator_call_1(
        this: LvalueRef<Const<Self>>,
        c: LvalueRef<Const<Circle>>,
    ) -> f64 {
        let this = (this.as_ptr() as *const Area);
        let c = (c.as_ptr() as *const Circle);
        return (((3_f64) * ((*c).r)) * ((*c).r));
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Sq>>) -> f64 {
        let this = (this.as_ptr() as *const Area);
        let s = (s.as_ptr() as *const Sq);
        return (((*s).s) * ((*s).s));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        v,
        std_variant_int__std_basic_string_char___double_::constructor_1_1()
    );
    libc::printf(
        c"%zu %d\n".as_ptr() as *const libc::c_char,
        (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v))),
        (*((get_89(LvalueRef::bind(&mut v))).as_ptr() as *mut i32)),
    );
    std_variant_int__std_basic_string_char___double_ :: operator_assign_12_const_char__ref_arr6arr_0_1_0 ( LvalueRef::bind(&raw mut v ) , & std::mem::transmute(*b"hello\0") , ) ;
    libc::printf(
        c"%zu %s\n".as_ptr() as *const libc::c_char,
        (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v))),
        ((*((get_81(LvalueRef::bind(&mut v))).as_ptr() as *mut Vec<libc::c_char>)).as_ptr()),
    );
    {
        temporary!(__tmp_4: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4 = 2.5_f64);
            std_variant_int__std_basic_string_char___double_::operator_assign_12_double_0_2_0(
                LvalueRef::bind(&raw mut v),
                RvalueRef::bind(&mut __tmp_4),
            )
        })
    };
    libc::printf(
        c"%d %g\n".as_ptr() as *const libc::c_char,
        (holds_alternative_80(LvalueRef::bind(&v)) as i32),
        (*((get_90(LvalueRef::bind(&mut v))).as_ptr() as *mut f64)),
    );
    {
        let mut p: *mut i32 =
            get_if_93((&mut v as *mut std_variant_int__std_basic_string_char___double_));
        if !(p).is_null() {
            libc::printf(c"no%d\n".as_ptr() as *const libc::c_char, (*p));
        } else {
            libc::printf(c"null\n".as_ptr() as *const libc::c_char);
        }
    }
    object!(
        w,
        std_variant_int__std_basic_string_char___double_::constructor_2(LvalueRef::bind(&v))
    );
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_5 = 7);
            std_variant_int__std_basic_string_char___double_::operator_assign_12_int_0_0_0(
                LvalueRef::bind(&raw mut w),
                RvalueRef::bind(&mut __tmp_5),
            )
        })
    };
    libc::printf(
        c"%zu %zu %d %d\n".as_ptr() as *const libc::c_char,
        (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v))),
        (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const w))),
        (({
            let _a: *const std_variant_int__std_basic_string_char___double_ = &v;
            operator_eq_105(LvalueRef::bind(_a), LvalueRef::bind(&w))
        }) as i32),
        (({
            let _a: *const std_variant_int__std_basic_string_char___double_ = &w;
            operator_lt_106(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32),
    );
    object!(s, (CxxVector<std_variant_Circle__Sq_>), |s| {
        Constructor::construct((s), ())
    });
    {
        temporary!(__tmp_7: Circle = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std_variant_Circle__Sq_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut s).bind_lvalue(),
            (temporary!(
                __tmp_6,
                std_variant_Circle__Sq_::constructor_4_1(
                    &raw mut __tmp_6,
                    RvalueRef::bind(temporary!(__tmp_7 = Circle { r: 1_f64 }))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_9: Sq = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std_variant_Circle__Sq_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut s).bind_lvalue(),
            (temporary!(
                __tmp_8,
                std_variant_Circle__Sq_::constructor_4_2(
                    &raw mut __tmp_8,
                    RvalueRef::bind(temporary!(__tmp_9 = Sq { s: 3_f64 }))
                )
            ))
            .bind_rvalue(),
        )
    };
    let mut t: f64 = 0_f64;
    {
        let mut __begin1: RandomAccessIterator<std_variant_Circle__Sq_> = (s).begin();
        let mut __end1: RandomAccessIterator<std_variant_Circle__Sq_> = (s).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut std_variant_Circle__Sq_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_variant_Circle__Sq_));
            {
                temporary!(__tmp_10: Area = ZeroInitialization::zero_init());
                t += ({
                    temporary!(__tmp_10 = <Area>::default());
                    visit_94(RvalueRef::bind(&mut __tmp_10), LvalueRef::bind(x))
                })
            };
        }
    }
    libc::printf(c"%g\n".as_ptr() as *const libc::c_char, (t));
    {
        temporary!(__tmp_11: ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_11 = ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut i : i32 , | { unsafe { libc:: printf ( c"int %d\n" .as_ptr() as *const libc::c_char , ( i ) , ) ;
} } ) .move_from() , __base_1 : FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | s: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let s = (s.as_ptr() as *const Vec<libc::c_char> ); libc:: printf ( c"str %s\n" .as_ptr() as *const libc::c_char , ( (( * s ) ).as_ptr() ) , ) ;
} } ) .move_from() , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut d : f64 , | { unsafe { libc:: printf ( c"dbl %g\n" .as_ptr() as *const libc::c_char , ( d ) , ) ;
} } ) .move_from() , } );
            visit_95(RvalueRef::bind(&mut __tmp_11), LvalueRef::bind(&mut w))
        })
    };
    {
        temporary!(__tmp_12: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_12 = lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<i32>| {
                        let x = (x.as_ptr() as *mut i32);
                        (*x) = ((*x) + (*x));
                    },
                    |x: LvalueRef<f64>| {
                        let x = (x.as_ptr() as *mut f64);
                        (*x) = ((*x) + (*x));
                    },
                    |x: LvalueRef<Vec<libc::c_char>>| {
                        let x = (x.as_ptr() as *mut Vec<libc::c_char>);
                        {
                            temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            {
                                (*x) = std::mem::replace(
                                    (&mut (*(temporary!(
                                        __tmp_13 = {
                                            let mut __s = ((*x).clone());
                                            __s.append_chars((*x).chars());
                                            __s
                                        }
                                    )))),
                                    vec![0],
                                );
                            }
                        };
                    }
                )
            );
            visit_96(RvalueRef::bind(&mut __tmp_12), LvalueRef::bind(&mut w))
        })
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((get_83(LvalueRef::bind(&mut w))).as_ptr() as *mut i32)),
    );
    {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_14 = 3);
            temporary!(__tmp_15 = ('x' as libc::c_char));
            std_variant_int__std_basic_string_char___double_::emplace_15_class_std_basic_string_char__int_char_0 ( LvalueRef::bind(&raw mut w ) , RvalueRef ::bind ( & mut __tmp_14 ) , RvalueRef ::bind ( & mut __tmp_15 ) , )
        })
    };
    {
        temporary!(__tmp_16: ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_16 = ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut _a0 : i32 , | { unsafe { libc:: printf ( c"i\n" .as_ptr() as *const libc::c_char , ) ;
} } ) .move_from() , __base_1 : FnPtr::<fn(LvalueRef<Vec<libc::c_char> >,)>::new ( | s: LvalueRef<Vec<libc::c_char> >, | { unsafe { let s = (s.as_ptr() as *mut Vec<libc::c_char> ); {let __s = ::std::slice::from_raw_parts((c"!" .as_ptr() ), libc::strlen((c"!" .as_ptr() ))).to_vec(); (( * s ) ).append_chars(&__s);} ;
libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char , ( (( * s ) ).as_ptr() ) , ) ;
} } ) .move_from() , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut _a0 : f64 , | { unsafe { } } ) .move_from() , } );
            visit_97(RvalueRef::bind(&mut __tmp_16), LvalueRef::bind(&mut w))
        })
    };
    let mut k: i32 = {
        temporary!(__tmp_17: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_17 = lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = (a.as_ptr() as *const Circle);
                        let b = (b.as_ptr() as *const Circle);
                        return if ((::std::mem::size_of::<Circle>())
                            == (::std::mem::size_of::<Circle>()))
                        {
                            1
                        } else {
                            2
                        };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = (a.as_ptr() as *const Sq);
                        let b = (b.as_ptr() as *const Sq);
                        return if ((::std::mem::size_of::<Sq>()) == (::std::mem::size_of::<Sq>())) {
                            1
                        } else {
                            2
                        };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = (a.as_ptr() as *const Sq);
                        let b = (b.as_ptr() as *const Circle);
                        return if ((::std::mem::size_of::<Sq>())
                            == (::std::mem::size_of::<Circle>()))
                        {
                            1
                        } else {
                            2
                        };
                    },
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = (a.as_ptr() as *const Circle);
                        let b = (b.as_ptr() as *const Sq);
                        return if ((::std::mem::size_of::<Circle>())
                            == (::std::mem::size_of::<Sq>()))
                        {
                            1
                        } else {
                            2
                        };
                    }
                )
            );
            let _variants_1: *mut std_variant_Circle__Sq_ = &mut (*(s).element((0_usize)));
            let _variants_2: *mut std_variant_Circle__Sq_ = &mut (*(s).element((1_usize)));
            visit_98(
                RvalueRef::bind(&mut __tmp_17),
                LvalueRef::bind(_variants_1),
                LvalueRef::bind(_variants_2),
            )
        })
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (k));
    object!(m, std_variant_std_monostate__int_::constructor_1_1());
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        (std_variant_std_monostate__int_::index(LvalueRef::bind(&raw const m))),
    );
    {
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_18 = 4);
            std_variant_std_monostate__int_::operator_assign_12_int_0_1_0(
                LvalueRef::bind(&raw mut m),
                RvalueRef::bind(&mut __tmp_18),
            )
        })
    };
    swap_107(LvalueRef::bind(&mut v), LvalueRef::bind(&mut w));
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v))),
        (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const w))),
    );
    object!(
        z,
        std_variant_int__std_basic_string_char___double_::constructor_3(RvalueRef::bind(&mut v))
    );
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*((get_91(LvalueRef::bind(&mut z))).as_ptr() as *mut Vec<libc::c_char>)).as_ptr()),
    );
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_Circle__Sq_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_variant_Circle__Sq_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_variant_Circle__Sq_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_Circle__Sq_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_Circle__Sq_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_Circle__Sq_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__std_basic_string_char___double_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_basic_string_char___double_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_variant_int__std_basic_string_char___double_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_basic_string_char___double_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_variant_std_monostate__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_std_monostate__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_std_monostate__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_std_monostate__int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut variant_npos_15);
    libcc2rs::LazyStatic::get(&raw mut __copies_18);
    libcc2rs::LazyStatic::get(&raw mut __moves_21);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_24);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_27);
    libcc2rs::LazyStatic::get(&raw mut __copies_31);
    libcc2rs::LazyStatic::get(&raw mut __moves_35);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_39);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_43);
    libcc2rs::LazyStatic::get(&raw mut __copies_53);
    libcc2rs::LazyStatic::get(&raw mut __moves_55);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_57);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_59);
    libcc2rs::LazyStatic::get(&raw mut variant_size_v_62);
    libcc2rs::LazyStatic::get(&raw mut variant_size_v_64);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_count_66);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_count_70);
}
