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
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_1_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub unsafe fn __invoke_2(f: RvalueRef<Area>, args: LvalueRef<Circle>) -> f64 {
    let f = f.as_ptr() as *mut Area;
    let args = args.as_ptr() as *mut Circle;
    {
        return Area::operator_call_1(LvalueRef::bind(&raw const (*f)), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(f: RvalueRef<Area>, args: LvalueRef<Sq>) -> f64 {
    let f = f.as_ptr() as *mut Area;
    let args = args.as_ptr() as *mut Sq;
    {
        return Area::operator_call_2(LvalueRef::bind(&raw const (*f)), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<i32>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).__base.call(*args);
        return;
    }
}
pub unsafe fn __invoke_5(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<f64>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
    let args = args.as_ptr() as *mut f64;
    {
        (*f).__base_2.call(*args);
        return;
    }
}
pub unsafe fn __invoke_6(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        (*f).__base_1.call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).spec::<fn(LvalueRef<i32>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_8(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut f64;
    {
        (*f).spec::<fn(LvalueRef<f64>)>(1)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Vec<libc::c_char>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        (*f).spec::<fn(LvalueRef<Vec<libc::c_char>>)>(2)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_10(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<i32>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).__base.call(*args);
        return;
    }
}
pub unsafe fn __invoke_11(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<f64>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
    let args = args.as_ptr() as *mut f64;
    {
        (*f).__base_2.call(*args);
        return;
    }
}
pub unsafe fn __invoke_12(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        (*f).__base_1.call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_13(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args_1 = args_1.as_ptr() as *mut Circle;
    let args_2 = args_2.as_ptr() as *mut Circle;
    {
        return {
            let _a: *const Circle = args_1;
            let _b: *const Circle = args_2;
            (*f).spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Circle>>) -> i32>(0)
                .call(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_14(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args_1 = args_1.as_ptr() as *mut Sq;
    let args_2 = args_2.as_ptr() as *mut Sq;
    {
        return {
            let _a: *const Sq = args_1;
            let _b: *const Sq = args_2;
            (*f).spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Sq>>) -> i32>(1)
                .call(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args_1 = args_1.as_ptr() as *mut Sq;
    let args_2 = args_2.as_ptr() as *mut Circle;
    {
        return (*f)
            .spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Circle>>) -> i32>(2)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_16(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args_1 = args_1.as_ptr() as *mut Circle;
    let args_2 = args_2.as_ptr() as *mut Sq;
    {
        return (*f)
            .spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Sq>>) -> i32>(3)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_construct_17(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = ((object) as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_18(object: LvalueRef<f64>, args: RvalueRef<f64>) {
    let object = object.as_ptr() as *mut f64;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_19(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_20(
    object: LvalueRef<Vec<libc::c_char>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = ((object) as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn __cpp2rust_construct_21(object: LvalueRef<f64>, args: LvalueRef<Const<f64>>) {
    let object = object.as_ptr() as *mut f64;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_22(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub static mut variant_npos_23: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
impl std_variant_Circle__Sq_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<Circle>) {
        let value = value.as_ptr() as *mut Circle;
        std___cpp2rust_variant_storage_true__Circle__Sq_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_variant_Circle__Sq_ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<Sq>) {
        let value = value.as_ptr() as *mut Sq;
        std___cpp2rust_variant_storage_true__Circle__Sq_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(value),
        );
    }
}
static mut __trivial_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_33: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_Circle__Sq_ {
    pub __base: std___cpp2rust_variant_storage_true__Circle__Sq_,
}
impl std_variant_Circle__Sq_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_Circle__Sq_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_Circle__Sq_;
        return if std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
}
impl std_variant_int__std_basic_string_char___double_ {
    pub unsafe fn construct(this: *mut Self) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
        );
    }
}
static mut __trivial_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((false) && (true)) });
static mut __copies_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __moves_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __copy_assigns_52: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __move_assigns_56: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__std_basic_string_char___double_ {
    pub __base: std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_,
}
impl std_variant_int__std_basic_string_char___double_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::constructor_1(
            &raw mut (*this).__base,
        );
        std_variant_int__std_basic_string_char___double_::__copy_20_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::constructor_1(
            &raw mut (*this).__base,
        );
        std_variant_int__std_basic_string_char___double_::__move_21_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
        return if std_variant_int__std_basic_string_char___double_::valueless_by_exception(
            LvalueRef::bind(this),
        ) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__std_basic_string_char___double_::__swap_25_0(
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
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                LvalueRef::bind(&raw mut (*other).__base),
            );
            std_variant_int__std_basic_string_char___double_::__move_21_0(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char___double_::__move_21_0(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut moved),
            );
        }
    }
    pub unsafe fn operator_assign_11_const_char__ref_arr6arr_0_1_0(
        this: LvalueRef<Self>,
        value: *const [libc::c_char; 6],
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        if ((*this).__base.__index as u64) == (1_u64) {
            match (
                { (*value).as_ptr() },
                ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
            ) {
                (mut __tmp_0, __tmp_1) => {
                    let mut __s =
                        ::std::slice::from_raw_parts(__tmp_0, libc::strlen(__tmp_0)).to_vec();
                    __s.push(0);
                    (*__tmp_1) = __s;
                }
            };
        } else {
            {
                temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_2 = {
                            let mut __tmp_3 = { (*value).as_ptr() };
                            std::slice::from_raw_parts(
                                __tmp_3,
                                (0..).take_while(|&i| *(__tmp_3).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    );
                    std_variant_int__std_basic_string_char___double_::emplace_12_1_class_std_basic_string_char__0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut __tmp_2 ) , )
                }
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_double_0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let value = value.as_ptr() as *mut f64;
        if ((*this).__base.__index as u64) == (2_u64) {
            (*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut f64)) = *value;
        } else {
            std_variant_int__std_basic_string_char___double_::emplace_12_2_double_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_int_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let value = value.as_ptr() as *mut i32;
        if ((*this).__base.__index as u64) == (0_u64) {
            (*((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32)) = *value;
        } else {
            std_variant_int__std_basic_string_char___double_::emplace_12_0_int_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char___double_::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut Vec<libc::c_char>,
        );
    }
    pub unsafe fn emplace_12_2_double_0(
        this: LvalueRef<Self>,
        args: RvalueRef<f64>,
    ) -> LvalueRef<f64> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut f64;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char___double_::__construct_19_2_double(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut f64,
        );
    }
    pub unsafe fn emplace_12_0_int_0(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut i32;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char___double_::__construct_19_0_int(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_1_int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<libc::c_char>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut libc::c_char;
        {
            let mut value: Vec<libc::c_char> = vec![*args_1; ((*args_0) as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_value = DestroyGuard::new(&raw mut value);
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char___double_::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut Vec<libc::c_char>,
        );
    }
    pub unsafe fn emplace_14_class_std_basic_string_char__int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<libc::c_char>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut libc::c_char;
        return LvalueRef::bind(
            (std_variant_int__std_basic_string_char___double_::emplace_12_1_int_char_0(
                LvalueRef::bind(this),
                RvalueRef::bind(args_0),
                RvalueRef::bind(args_1),
            ))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    unsafe fn __construct_19_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_17(
            LvalueRef::bind(
                (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_double(this: LvalueRef<Self>, args: RvalueRef<f64>) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut f64;
        __cpp2rust_construct_18(
            LvalueRef::bind(
                (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_19(
            LvalueRef::bind(
                (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        __cpp2rust_construct_20(
            LvalueRef::bind(
                (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_const_double_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<f64>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *const f64;
        __cpp2rust_construct_21(
            LvalueRef::bind(
                (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_22(
            LvalueRef::bind(
                (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__std_basic_string_char___double_::__construct_19_0_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_63(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__copy_20_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__std_basic_string_char___double_::__construct_19_1_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_64 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__std_basic_string_char___double_::__copy_20_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (2_u64) {
                std_variant_int__std_basic_string_char___double_::__construct_19_2_const_double_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_65(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const f64,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__copy_20_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
        {}
    }
    unsafe fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__std_basic_string_char___double_::__construct_19_0_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut i32,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__move_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__std_basic_string_char___double_::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_60 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__std_basic_string_char___double_::__move_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (2_u64) {
                std_variant_int__std_basic_string_char___double_::__construct_19_2_double(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut f64,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__move_21_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {}
    }
    unsafe fn __swap_25_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                swap(
                    ((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut i32)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__swap_25_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                swap(
                    ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__swap_25_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (2_u64) {
                swap(
                    ((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut f64)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut f64)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__std_basic_string_char___double_::__swap_25_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {}
    }
}
impl std_variant_std_monostate__int_ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_true__std_monostate__int_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
        );
    }
}
static mut __trivial_66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_68: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_70: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_74: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_std_monostate__int_ {
    pub __base: std___cpp2rust_variant_storage_true__std_monostate__int_,
}
impl std_variant_std_monostate__int_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_std_monostate__int_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_std_monostate__int_;
        return if std_variant_std_monostate__int_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn operator_assign_11_int_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_std_monostate__int_> {
        let this = this.as_ptr() as *mut std_variant_std_monostate__int_;
        let value = value.as_ptr() as *mut i32;
        if ((*this).__base.__index as u64) == (1_u64) {
            (*((__cpp2rust_alternative_76(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32)) = *value;
        } else {
            std_variant_std_monostate__int_::emplace_12_1_int_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_int_0(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_std_monostate__int_;
        let args = args.as_ptr() as *mut i32;
        {
            std___cpp2rust_variant_storage_true__std_monostate__int_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_std_monostate__int_::__construct_19_1_int(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_76(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    unsafe fn __construct_19_1_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_std_monostate__int_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_22(
            LvalueRef::bind(
                (__cpp2rust_alternative_76(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
}
pub static mut variant_size_v_77: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (3 as u64) as usize });
pub static mut variant_size_v_79: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (2 as u64) as usize });
pub static mut __cpp2rust_count_81: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        ((false as usize) as usize).wrapping_add(
            ((false as usize) as usize)
                .wrapping_add(((true as usize) as usize).wrapping_add(0_usize) as usize)
                as usize,
        )
    });
pub unsafe fn __cpp2rust_index_among_85() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_86() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_87() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_87() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_88() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_88() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_89() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_90() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_90() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __cpp2rust_moves_into_variant_91: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_93: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_is_made_first_96: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<Vec<libc::c_char>>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
pub static mut __cpp2rust_is_made_first_100: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<f64>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
pub static mut __cpp2rust_is_made_first_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
pub static mut __cpp2rust_is_made_first_108: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_67: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(
            std___cpp2rust_union_false__int__std_basic_string_char___double_ { first: 0_i32 },
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_basic_string_char___double_>,
}
impl std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(
            std___cpp2rust_union_false__int__std_basic_string_char___double_ {
                none: (0 as libc::c_char),
            },
        );
    }
}
impl Destructible for std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char___double_;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__double_>,
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub union std___cpp2rust_union_false__double_ {
    pub none: libc::c_char,
    pub first: f64,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__double_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_false_ {
    __empty: u8,
}
impl std___cpp2rust_union_true__Circle__Sq_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<Circle>,
    ) {
        let args = args.as_ptr() as *mut Circle;
        this.write(std___cpp2rust_union_true__Circle__Sq_ { first: (*args) });
    }
}
impl std___cpp2rust_union_true__Circle__Sq_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<Sq>,
    ) {
        let args = args.as_ptr() as *mut Sq;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__Sq_::construct_1(
            &raw mut (*this).rest,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__Circle__Sq_ {
    pub none: libc::c_char,
    pub first: Circle,
    pub rest: std___cpp2rust_union_true__Sq_,
}
impl std___cpp2rust_union_true__Circle__Sq_ {}
impl std___cpp2rust_union_true__Sq_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<Sq>,
    ) {
        let args = args.as_ptr() as *mut Sq;
        this.write(std___cpp2rust_union_true__Sq_ { first: (*args) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__Sq_ {
    pub none: libc::c_char,
    pub first: Sq,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__Sq_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
impl std___cpp2rust_union_true__std_monostate__int_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_true__std_monostate__int_ {
            first: <std_monostate>::default(),
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__std_monostate__int_ {
    pub none: libc::c_char,
    pub first: std_monostate,
    pub rest: std___cpp2rust_union_true__int_,
}
impl std___cpp2rust_union_true__std_monostate__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__int_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__int_ {}
pub unsafe fn __cpp2rust_alternative_62(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_60(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_139(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_139(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_61(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_140(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *mut f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_140(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_141(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__double_>()),
            )))
            .as_ptr() as *mut f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_141(
    all: LvalueRef<std___cpp2rust_union_false__double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__double_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_65(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all =
        all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_142(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_142(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_143(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__double_>()),
            )))
            .as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_143(
    all: LvalueRef<Const<std___cpp2rust_union_false__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__double_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_64(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all =
        all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_144(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_144(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_63(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let all =
        all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_145(
    all: LvalueRef<std___cpp2rust_union_true__Circle__Sq_>,
) -> LvalueRef<Sq> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__Circle__Sq_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_146(LvalueRef::bind(&mut (*all).rest))).as_ptr() as *mut Sq,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_146(
    all: LvalueRef<std___cpp2rust_union_true__Sq_>,
) -> LvalueRef<Sq> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__Sq_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_147(
    all: LvalueRef<std___cpp2rust_union_true__Circle__Sq_>,
) -> LvalueRef<Circle> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__Circle__Sq_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_76(
    all: LvalueRef<std___cpp2rust_union_true__std_monostate__int_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__std_monostate__int_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_148(LvalueRef::bind(&mut (*all).rest))).as_ptr() as *mut i32,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_148(
    all: LvalueRef<std___cpp2rust_union_true__int_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__int__std_basic_string_char___double_::construct_1(
            &raw mut (*this).__all,
            index,
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    pub __all: std___cpp2rust_union_false__int__std_basic_string_char___double_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_false__int__std_basic_string_char___double_::constructor_1(
            &raw mut (*this).__all,
        );
        (&raw mut (*this).__index).write((18446744073709551615 as usize) as u8);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_0(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut Vec<libc::c_char>,
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_;
        {
            if ((*this).__index as u64) == (2_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut f64;
            } else {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_3 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_3(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
            LvalueRef::bind(this),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std___cpp2rust_variant_storage_true__Circle__Sq_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<Circle>,
    ) {
        let args = args.as_ptr() as *mut Circle;
        std___cpp2rust_union_true__Circle__Sq_::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_true__Circle__Sq_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<Sq>,
    ) {
        let args = args.as_ptr() as *mut Sq;
        std___cpp2rust_union_true__Circle__Sq_::construct_2(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(1_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__Circle__Sq_ {
    pub __all: std___cpp2rust_union_true__Circle__Sq_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__Circle__Sq_ {}
impl std___cpp2rust_variant_storage_true__std_monostate__int_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_true__std_monostate__int_::construct_1(&raw mut (*this).__all, index);
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__std_monostate__int_ {
    pub __all: std___cpp2rust_union_true__std_monostate__int_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__std_monostate__int_ {
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_true__std_monostate__int_;
        (*this).__index = (18446744073709551615 as usize) as u8;
    }
}
impl std_variant_Circle__Sq_ {}
impl std_variant_Circle__Sq_ {}
impl std_variant_int__std_basic_string_char___double_ {}
impl std_variant_std_monostate__int_ {}
pub unsafe fn holds_alternative_149(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let v = v.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    const _: () = assert!(true, "__cpp2rust_count<T, Ts...> == 1");;
    return (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) == (__cpp2rust_index_among_86());
}
pub unsafe fn get_150(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_151(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut Vec<libc::c_char>,
    );
}
pub unsafe fn get_152(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (2_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut f64,
    );
}
pub unsafe fn get_153(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Circle> {
    let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
    if (std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_147(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut Circle,
    );
}
pub unsafe fn get_154(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Sq> {
    let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
    if (std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_145(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut Sq,
    );
}
pub unsafe fn get_155(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let v = v.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_63(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_156(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let v = v.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_64(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn get_157(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let v = v.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*v))))
        != (2_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_65(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const f64,
    );
}
pub unsafe fn get_158(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    return LvalueRef::bind((get_150(LvalueRef::bind(v))).as_ptr() as *mut i32);
}
pub unsafe fn get_159(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    return LvalueRef::bind((get_152(LvalueRef::bind(v))).as_ptr() as *mut f64);
}
pub unsafe fn get_160(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    return LvalueRef::bind((get_151(LvalueRef::bind(v))).as_ptr() as *mut Vec<libc::c_char>);
}
pub unsafe fn get_if_161(mut v: *mut std_variant_int__std_basic_string_char___double_) -> *mut i32 {
    return if (!((v).is_null()))
        && ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*(v).cast_const()),
        ))) == (0_u64 as usize))
    {
        (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut i32
    } else {
        std::ptr::null_mut()
    };
}
pub unsafe fn get_if_162(mut v: *mut std_variant_int__std_basic_string_char___double_) -> *mut i32 {
    return get_if_161(v);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_double__1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_double__1_ {
    pub unsafe fn visit_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_ptr() as *mut Area;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        return std___cpp2rust_visitor_double__1_::visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
    }
    pub unsafe fn visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_ptr() as *mut Area;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        {
            if (std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_double__1_::visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
            }
        }
        return std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Circle_ref(
            RvalueRef::bind(f),
            LvalueRef::bind((get_153(LvalueRef::bind(v))).as_ptr() as *mut Circle),
        );
    }
    pub unsafe fn visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_ptr() as *mut Area;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        {}
        return std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Sq_ref(
            RvalueRef::bind(f),
            LvalueRef::bind((get_154(LvalueRef::bind(v))).as_ptr() as *mut Sq),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_double__0_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_double__0_ {
    pub unsafe fn visit_1_struct_Area_struct_Sq_ref(
        f: RvalueRef<Area>,
        args: LvalueRef<Sq>,
    ) -> f64 {
        let f = f.as_ptr() as *mut Area;
        let args = args.as_ptr() as *mut Sq;
        {
            return __invoke_3(RvalueRef::bind(f), LvalueRef::bind(args));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_struct_Area_struct_Circle_ref(
        f: RvalueRef<Area>,
        args: LvalueRef<Circle>,
    ) -> f64 {
        let f = f.as_ptr() as *mut Area;
        let args = args.as_ptr() as *mut Circle;
        {
            return __invoke_2(RvalueRef::bind(f), LvalueRef::bind(args));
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
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_void__1_ {
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_150 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_151 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {}
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_152 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut f64   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
            RvalueRef::bind(f),
            LvalueRef::bind((get_150(LvalueRef::bind(v))).as_ptr() as *mut i32),
        );
        return;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_151 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {}
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__double_ref(
            RvalueRef::bind(f),
            LvalueRef::bind((get_152(LvalueRef::bind(v))).as_ptr() as *mut f64),
        );
        return;
    }
    pub unsafe fn visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_150 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {
            if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_151 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
        let v = v.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
        {}
        std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_152 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut f64   ) , ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_void__0_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_void__0_ {
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
        let args = args.as_ptr() as *mut f64;
        {
            __invoke_5(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            __invoke_6(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
        let args = args.as_ptr() as *mut i32;
        {
            __invoke_4(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *mut f64;
        {
            __invoke_8(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            __invoke_9(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *mut i32;
        {
            __invoke_7(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
        let args = args.as_ptr() as *mut f64;
        {
            __invoke_11(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            __invoke_12(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
        let args = args.as_ptr() as *mut i32;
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
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int__2_ {
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut std_variant_Circle__Sq_;
        return {
            let _v: *mut std_variant_Circle__Sq_ = v;
            let _rest: *mut std_variant_Circle__Sq_ = rest;
            std___cpp2rust_visitor_int__2_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
        };
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut std_variant_Circle__Sq_;
        {
            if (std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return {
                    let _v: *mut std_variant_Circle__Sq_ = v;
                    let _rest: *mut std_variant_Circle__Sq_ = rest;
                    std___cpp2rust_visitor_int__2_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
                };
            }
        }
        return {
            let _v: *mut std_variant_Circle__Sq_ = rest;
            let _rest: *mut Circle = (get_153(LvalueRef::bind(v))).as_ptr() as *mut Circle;
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
        };
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut std_variant_Circle__Sq_;
        {}
        return {
            let _v: *mut std_variant_Circle__Sq_ = rest;
            let _rest: *mut Sq = (get_154(LvalueRef::bind(v))).as_ptr() as *mut Sq;
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int__1_ {
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut Sq;
        return std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut Circle;
        return std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut Sq;
        {
            if (std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_153 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Circle   ) , ) ;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut Sq;
        {}
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_154 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Sq   ) , ) ;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut Circle;
        {
            if (std_variant_Circle__Sq_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Circle_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_153 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Circle   ) , ) ;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_Circle__Sq_;
        let rest = rest.as_ptr() as *mut Circle;
        {}
        return std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Sq_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_154 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Sq   ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__0_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int__0_ {
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args_1 = args_1.as_ptr() as *mut Sq;
        let args_2 = args_2.as_ptr() as *mut Sq;
        {
            return {
                let _args_1: *mut Sq = args_1;
                let _args_2: *mut Sq = args_2;
                __invoke_14(
                    RvalueRef::bind(f),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args_1 = args_1.as_ptr() as *mut Sq;
        let args_2 = args_2.as_ptr() as *mut Circle;
        {
            return __invoke_15(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Circle>,
        args_2: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args_1 = args_1.as_ptr() as *mut Circle;
        let args_2 = args_2.as_ptr() as *mut Sq;
        {
            return __invoke_16(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Circle>,
        args_2: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args_1 = args_1.as_ptr() as *mut Circle;
        let args_2 = args_2.as_ptr() as *mut Circle;
        {
            return {
                let _args_1: *mut Circle = args_1;
                let _args_2: *mut Circle = args_2;
                __invoke_13(
                    RvalueRef::bind(f),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn visit_163(f: RvalueRef<Area>, variants: LvalueRef<std_variant_Circle__Sq_>) -> f64 {
    let f = f.as_ptr() as *mut Area;
    let variants = variants.as_ptr() as *mut std_variant_Circle__Sq_;
    if (std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(&raw const (*variants))))
        || (false)
    {
        std::process::abort();
    }
    return std___cpp2rust_visitor_double__1_::visit_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
}
pub unsafe fn visit_164(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__  ;
    let variants = variants.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants),
    ))) || (false)
    {
        std::process::abort();
    }
    std___cpp2rust_visitor_void__1_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn visit_165(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let variants = variants.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants),
    ))) || (false)
    {
        std::process::abort();
    }
    std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn visit_166(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f =  f.as_ptr() as *mut ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__  ;
    let variants = variants.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants),
    ))) || (false)
    {
        std::process::abort();
    }
    std___cpp2rust_visitor_void__1_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn visit_167(
    f: RvalueRef<FnPtr<Generic>>,
    variants_1: LvalueRef<std_variant_Circle__Sq_>,
    variants_2: LvalueRef<std_variant_Circle__Sq_>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let variants_1 = variants_1.as_ptr() as *mut std_variant_Circle__Sq_;
    let variants_2 = variants_2.as_ptr() as *mut std_variant_Circle__Sq_;
    if (std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(&raw const (*variants_1))))
        || ((std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(
            &raw const (*variants_2),
        ))) || (false))
    {
        std::process::abort();
    }
    return {
        let _v: *mut std_variant_Circle__Sq_ = variants_1;
        let _rest: *mut std_variant_Circle__Sq_ = variants_2;
        std___cpp2rust_visitor_int__2_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( _v ) , LvalueRef ::bind ( _rest ) , )
    };
}
pub unsafe fn __cpp2rust_variant_equal_168(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    {
        if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (0_u64 as usize)
        {
            return __cpp2rust_variant_equal_169(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_155(LvalueRef::bind(a))).as_ptr() as *const i32))
        == (*((get_155(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_equal_169(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    {
        if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (1_u64 as usize)
        {
            return __cpp2rust_variant_equal_170(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (&(*((get_156(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
        == (&(*((get_156(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)));
}
pub unsafe fn __cpp2rust_variant_equal_170(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    {}
    return (*((get_157(LvalueRef::bind(a))).as_ptr() as *const f64))
        == (*((get_157(LvalueRef::bind(b))).as_ptr() as *const f64));
}
pub unsafe fn __cpp2rust_variant_less_171(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    {
        if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (0_u64 as usize)
        {
            return __cpp2rust_variant_less_172(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_155(LvalueRef::bind(a))).as_ptr() as *const i32))
        < (*((get_155(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_less_172(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    {
        if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        ))) != (1_u64 as usize)
        {
            return __cpp2rust_variant_less_173(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_156(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
        .compare_chars(
            (*((get_156(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
        )
        .is_lt();
}
pub unsafe fn __cpp2rust_variant_less_173(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    {}
    return (*((get_157(LvalueRef::bind(a))).as_ptr() as *const f64))
        < (*((get_157(LvalueRef::bind(b))).as_ptr() as *const f64));
}
pub unsafe fn operator_eq_174(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*b),
        )))
    {
        return false;
    }
    return (std_variant_int__std_basic_string_char___double_::valueless_by_exception(
        LvalueRef::bind(&raw const (*a)),
    )) || (__cpp2rust_variant_equal_168(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_lt_175(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char___double_;
    if (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*b),
        )))
    {
        return ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
            &raw const (*a),
        )))
        .wrapping_add(1_usize))
            < ((std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*b),
            )))
            .wrapping_add(1_usize));
    }
    return (!(std_variant_int__std_basic_string_char___double_::valueless_by_exception(
        LvalueRef::bind(&raw const (*a)),
    ))) && (__cpp2rust_variant_less_171(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn swap_176(
    a: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    b: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let a = a.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
    let b = b.as_ptr() as *mut std_variant_int__std_basic_string_char___double_;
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
    __empty: EmptyObject,
}
impl Area {
    pub unsafe fn operator_call_1(
        this: LvalueRef<Const<Self>>,
        c: LvalueRef<Const<Circle>>,
    ) -> f64 {
        let this = this.as_ptr() as *const Area;
        let c = c.as_ptr() as *const Circle;
        return ((3_f64) * ((*c).r)) * ((*c).r);
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Sq>>) -> f64 {
        let this = this.as_ptr() as *const Area;
        let s = s.as_ptr() as *const Sq;
        return ((*s).s) * ((*s).s);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, std_variant_int__std_basic_string_char___double_());
    libc::printf(
        c"%zu %d\n".as_ptr() as *const libc::c_char,
        std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v)),
        *((get_158(LvalueRef::bind(&mut v))).as_ptr() as *mut i32),
    );
    std_variant_int__std_basic_string_char___double_ :: operator_assign_11_const_char__ref_arr6arr_0_1_0 ( LvalueRef::bind(&raw mut v ) , & std::mem::transmute(*b"hello\0") , ) ;
    libc::printf(
        c"%zu %s\n".as_ptr() as *const libc::c_char,
        std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v)),
        (*((get_151(LvalueRef::bind(&mut v))).as_ptr() as *mut Vec<libc::c_char>)).as_ptr(),
    );
    {
        temporary!(__tmp_4: f64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = 2.5_f64);
            std_variant_int__std_basic_string_char___double_::operator_assign_11_double_0_2_0(
                LvalueRef::bind(&raw mut v),
                RvalueRef::bind(&mut __tmp_4),
            )
        }
    };
    libc::printf(
        c"%d %g\n".as_ptr() as *const libc::c_char,
        holds_alternative_149(LvalueRef::bind(&v)) as i32,
        *((get_159(LvalueRef::bind(&mut v))).as_ptr() as *mut f64),
    );
    {
        let mut p: *mut i32 =
            get_if_162(&mut v as *mut std_variant_int__std_basic_string_char___double_);
        if !(p).is_null() {
            libc::printf(c"no%d\n".as_ptr() as *const libc::c_char, *p);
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
        {
            temporary!(__tmp_5 = 7);
            std_variant_int__std_basic_string_char___double_::operator_assign_11_int_0_0_0(
                LvalueRef::bind(&raw mut w),
                RvalueRef::bind(&mut __tmp_5),
            )
        }
    };
    libc::printf(
        c"%zu %zu %d %d\n".as_ptr() as *const libc::c_char,
        std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v)),
        std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const w)),
        ({
            let _a: *const std_variant_int__std_basic_string_char___double_ = &v;
            operator_eq_174(LvalueRef::bind(_a), LvalueRef::bind(&w))
        }) as i32,
        ({
            let _a: *const std_variant_int__std_basic_string_char___double_ = &w;
            operator_lt_175(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32,
    );
    object!(s, CxxVector<std_variant_Circle__Sq_>, |s| {
        Constructor::construct(s, ())
    });
    {
        temporary!(__tmp_6: Circle = ZeroInitialization::zero_init());
        CxxVector::push_back((&mut s).bind_lvalue(), {
            let mut __v: std_variant_Circle__Sq_ = ZeroInitialization::zero_init();
            std_variant_Circle__Sq_::constructor_4_1(
                &raw mut __v,
                RvalueRef::bind(temporary!(__tmp_6 = Circle { r: 1_f64 })),
            );
            __v
        })
    };
    {
        temporary!(__tmp_7: Sq = ZeroInitialization::zero_init());
        CxxVector::push_back((&mut s).bind_lvalue(), {
            let mut __v: std_variant_Circle__Sq_ = ZeroInitialization::zero_init();
            std_variant_Circle__Sq_::constructor_4_2(
                &raw mut __v,
                RvalueRef::bind(temporary!(__tmp_7 = Sq { s: 3_f64 })),
            );
            __v
        })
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
                temporary!(__tmp_8: Area = ZeroInitialization::zero_init());
                t += {
                    temporary!(__tmp_8 = <Area>::default());
                    visit_163(RvalueRef::bind(&mut __tmp_8), LvalueRef::bind(x))
                }
            };
        }
    }
    libc::printf(c"%g\n".as_ptr() as *const libc::c_char, t);
    {
        temporary!(__tmp_9: ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_9 = ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut i : i32 , | { unsafe { libc:: printf ( c"int %d\n" .as_ptr() as *const libc::c_char ,   i   , ) ;
} } ) .move_from() , __base_1 : FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | s: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let s =  s.as_ptr() as *const Vec<libc::c_char>  ; libc:: printf ( c"str %s\n" .as_ptr() as *const libc::c_char ,   (  * s   ).as_ptr()   , ) ;
} } ) .move_from() , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut d : f64 , | { unsafe { libc:: printf ( c"dbl %g\n" .as_ptr() as *const libc::c_char ,   d   , ) ;
} } ) .move_from() , } );
            visit_164(RvalueRef::bind(&mut __tmp_9), LvalueRef::bind(&mut w))
        }
    };
    {
        temporary!(__tmp_10: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_10 = lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<i32>| {
                        let x = x.as_ptr() as *mut i32;
                        (*x) = (*x) + (*x);
                    },
                    |x: LvalueRef<f64>| {
                        let x = x.as_ptr() as *mut f64;
                        (*x) = (*x) + (*x);
                    },
                    |x: LvalueRef<Vec<libc::c_char>>| {
                        let x = x.as_ptr() as *mut Vec<libc::c_char>;
                        {
                            temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            {
                                (*x) = std::mem::replace(
                                    &mut (*(temporary!(
                                        __tmp_11 = {
                                            let mut __s = (*x).clone();
                                            __s.append_chars((*x).chars());
                                            __s
                                        }
                                    ))),
                                    vec![0],
                                );
                            }
                        };
                    }
                )
            );
            visit_165(RvalueRef::bind(&mut __tmp_10), LvalueRef::bind(&mut w))
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((get_150(LvalueRef::bind(&mut w))).as_ptr() as *mut i32),
    );
    {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_12 = 3);
            temporary!(__tmp_13 = 'x' as libc::c_char);
            std_variant_int__std_basic_string_char___double_::emplace_14_class_std_basic_string_char__int_char_0 ( LvalueRef::bind(&raw mut w ) , RvalueRef ::bind ( & mut __tmp_12 ) , RvalueRef ::bind ( & mut __tmp_13 ) , )
        }
    };
    {
        temporary!(__tmp_14: ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut _a0 : i32 , | { unsafe { libc:: printf ( c"i\n" .as_ptr() as *const libc::c_char , ) ;
} } ) .move_from() , __base_1 : FnPtr::<fn(LvalueRef<Vec<libc::c_char> >,)>::new ( | s: LvalueRef<Vec<libc::c_char> >, | { unsafe { let s =  s.as_ptr() as *mut Vec<libc::c_char>  ; {let __s = ::std::slice::from_raw_parts( c"!" .as_ptr()  , libc::strlen( c"!" .as_ptr()  )).to_vec(); (  * s   ).append_chars(&__s);} ;
libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (  * s   ).as_ptr()   , ) ;
} } ) .move_from() , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut _a0 : f64 , | { unsafe { } } ) .move_from() , } );
            visit_166(RvalueRef::bind(&mut __tmp_14), LvalueRef::bind(&mut w))
        }
    };
    let mut k: i32 = {
        temporary!(__tmp_15: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_15 = lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = a.as_ptr() as *const Circle;
                        let b = b.as_ptr() as *const Circle;
                        return if (::std::mem::size_of::<Circle>())
                            == (::std::mem::size_of::<Circle>())
                        {
                            1
                        } else {
                            2
                        };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = a.as_ptr() as *const Sq;
                        let b = b.as_ptr() as *const Sq;
                        return if (::std::mem::size_of::<Sq>()) == (::std::mem::size_of::<Sq>()) {
                            1
                        } else {
                            2
                        };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = a.as_ptr() as *const Sq;
                        let b = b.as_ptr() as *const Circle;
                        return if (::std::mem::size_of::<Sq>()) == (::std::mem::size_of::<Circle>())
                        {
                            1
                        } else {
                            2
                        };
                    },
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = a.as_ptr() as *const Circle;
                        let b = b.as_ptr() as *const Sq;
                        return if (::std::mem::size_of::<Circle>()) == (::std::mem::size_of::<Sq>())
                        {
                            1
                        } else {
                            2
                        };
                    }
                )
            );
            let _variants_1: *mut std_variant_Circle__Sq_ = &mut (*(s).element(0_usize));
            let _variants_2: *mut std_variant_Circle__Sq_ = &mut (*(s).element(1_usize));
            visit_167(
                RvalueRef::bind(&mut __tmp_15),
                LvalueRef::bind(_variants_1),
                LvalueRef::bind(_variants_2),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, k);
    object!(m, std_variant_std_monostate__int_::construct_1());
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        std_variant_std_monostate__int_::index(LvalueRef::bind(&raw const m)),
    );
    {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_16 = 4);
            std_variant_std_monostate__int_::operator_assign_11_int_0_1_0(
                LvalueRef::bind(&raw mut m),
                RvalueRef::bind(&mut __tmp_16),
            )
        }
    };
    swap_176(LvalueRef::bind(&mut v), LvalueRef::bind(&mut w));
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const v)),
        std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(&raw const w)),
    );
    object!(
        z,
        std_variant_int__std_basic_string_char___double_::constructor_3(RvalueRef::bind(&mut v))
    );
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*((get_160(LvalueRef::bind(&mut z))).as_ptr() as *mut Vec<libc::c_char>)).as_ptr(),
    );
    return 0;
}
pub unsafe fn allocator_allocate_177(
    self_: LvalueRef<CxxAllocator<std_variant_Circle__Sq_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_variant_Circle__Sq_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_variant_Circle__Sq_>;
    return <CxxAllocator<std_variant_Circle__Sq_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_178(
    _a0: LvalueRef<Const<CxxAllocator<std_variant_Circle__Sq_>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_variant_Circle__Sq_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_variant_Circle__Sq_>() as u64) as usize;
}
pub unsafe fn allocator_construct_179(
    _a0: LvalueRef<CxxAllocator<std_variant_Circle__Sq_>>,
    mut object: *mut std_variant_Circle__Sq_,
    args: RvalueRef<std_variant_Circle__Sq_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_variant_Circle__Sq_>;
    let args = args.as_ptr() as *mut std_variant_Circle__Sq_;
    {
        let __p: *mut std_variant_Circle__Sq_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_180(
    _a0: LvalueRef<CxxAllocator<std_variant_Circle__Sq_>>,
    mut object: *mut std_variant_Circle__Sq_,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_variant_Circle__Sq_>;
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_Circle__Sq_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Destructible for std___cpp2rust_union_false__double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std___cpp2rust_union_false__double_::destroy is never defined")
    }
}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_basic_string_char___double_::destroy is never defined"
        )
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const variant_npos_23);
    std::cell::LazyCell::force(&*&raw const __trivial_24);
    std::cell::LazyCell::force(&*&raw const __copies_27);
    std::cell::LazyCell::force(&*&raw const __moves_30);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_33);
    std::cell::LazyCell::force(&*&raw const __move_assigns_36);
    std::cell::LazyCell::force(&*&raw const __trivial_40);
    std::cell::LazyCell::force(&*&raw const __copies_44);
    std::cell::LazyCell::force(&*&raw const __moves_48);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_52);
    std::cell::LazyCell::force(&*&raw const __move_assigns_56);
    std::cell::LazyCell::force(&*&raw const __trivial_66);
    std::cell::LazyCell::force(&*&raw const __copies_68);
    std::cell::LazyCell::force(&*&raw const __moves_70);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_72);
    std::cell::LazyCell::force(&*&raw const __move_assigns_74);
    std::cell::LazyCell::force(&*&raw const variant_size_v_77);
    std::cell::LazyCell::force(&*&raw const variant_size_v_79);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_count_81);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_91);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_93);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_95);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_96);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_100);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_104);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_108);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_43);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_42);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_41);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_26);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_25);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_67);
}
