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
pub unsafe fn __invoke_2(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) -> f64 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut f64;
    {
        return (*f).spec::<fn(f64) -> f64>(0).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).spec::<fn(i32) -> i32>(1).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut variant_npos_4: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_int__double_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_true__int__double_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_variant_int__double_ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std___cpp2rust_variant_storage_true__int__double_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(value),
        );
    }
}
static mut __trivial_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_int__double_ {
    pub __base: std___cpp2rust_variant_storage_true__int__double_,
}
impl std_variant_int__double_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__double_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__double_;
        return if std_variant_int__double_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
}
pub static mut variant_size_v_20: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (2 as u64) as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_true__int__double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(std___cpp2rust_union_true__int__double_ { first: (*args) });
    }
}
impl std___cpp2rust_union_true__int__double_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__double_::construct_1(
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
pub union std___cpp2rust_union_true__int__double_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: std___cpp2rust_union_true__double_,
}
impl std___cpp2rust_union_true__int__double_ {}
impl std___cpp2rust_union_true__double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(std___cpp2rust_union_true__double_ { first: (*args) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__double_ {
    pub none: libc::c_char,
    pub first: f64,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__double_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_32(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__int__double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_33(LvalueRef::bind(&(*all).rest))).as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_33(
    all: LvalueRef<Const<std___cpp2rust_union_true__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__double_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_34(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__double_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__int__double_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_35(
    all: LvalueRef<std___cpp2rust_union_true__int__double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_36(LvalueRef::bind(&mut (*all).rest))).as_ptr() as *mut f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_36(
    all: LvalueRef<std___cpp2rust_union_true__double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__double_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_37(
    all: LvalueRef<std___cpp2rust_union_true__int__double_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__double_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__double_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_true__int__double_::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_true__int__double_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        std___cpp2rust_union_true__int__double_::construct_2(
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
pub struct std___cpp2rust_variant_storage_true__int__double_ {
    pub __all: std___cpp2rust_union_true__int__double_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__double_ {}
impl std_variant_int__double_ {}
impl std_variant_int__double_ {}
pub unsafe fn get_38(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<f64> {
    let v = v.as_ptr() as *mut std_variant_int__double_;
    if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_35(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut f64,
    );
}
pub unsafe fn get_39(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<i32> {
    let v = v.as_ptr() as *mut std_variant_int__double_;
    if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_37(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_40(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = v.as_ptr() as *const std_variant_int__double_;
    if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_32(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const f64,
    );
}
pub unsafe fn get_41(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<i32>> {
    let v = v.as_ptr() as *const std_variant_int__double_;
    if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_34(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const i32,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_long__1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_long__1_ {
    pub unsafe fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__double_;
        return std___cpp2rust_visitor_long__1_::visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__double_;
        {
            if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_long__1_::visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
            }
        }
        return std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_39 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) , ) ;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__double_;
        {}
        return std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_38 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut f64   ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_long__0_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_long__0_ {
    pub unsafe fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) -> i64 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *mut f64;
        {
            return __invoke_2(RvalueRef::bind(f), LvalueRef::bind(args)) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) -> i64 {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *mut i32;
        {
            return __invoke_3(RvalueRef::bind(f), LvalueRef::bind(args)) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn visit_42(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<std_variant_int__double_>,
) -> i64 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let variants = variants.as_ptr() as *mut std_variant_int__double_;
    if (std_variant_int__double_::valueless_by_exception(LvalueRef::bind(&raw const (*variants))))
        || (false)
    {
        std::process::abort();
    }
    return std___cpp2rust_visitor_long__1_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
}
pub unsafe fn __cpp2rust_variant_equal_43(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__double_;
    let b = b.as_ptr() as *const std_variant_int__double_;
    {
        if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*a)))) != (0_u64 as usize) {
            return __cpp2rust_variant_equal_44(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_41(LvalueRef::bind(a))).as_ptr() as *const i32))
        == (*((get_41(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_equal_44(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__double_;
    let b = b.as_ptr() as *const std_variant_int__double_;
    {}
    return (*((get_40(LvalueRef::bind(a))).as_ptr() as *const f64))
        == (*((get_40(LvalueRef::bind(b))).as_ptr() as *const f64));
}
pub unsafe fn operator_eq_45(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__double_;
    let b = b.as_ptr() as *const std_variant_int__double_;
    if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__double_::index(LvalueRef::bind(&raw const (*b))))
    {
        return false;
    }
    return (std_variant_int__double_::valueless_by_exception(LvalueRef::bind(&raw const (*a))))
        || (__cpp2rust_variant_equal_43(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn __cpp2rust_variant_compare_46(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.as_ptr() as *const std_variant_int__double_;
    let b = b.as_ptr() as *const std_variant_int__double_;
    {
        if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*a)))) != (0_u64 as usize) {
            return __cpp2rust_variant_compare_47(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return libcc2rs::PartialOrdering::from(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(*((get_41(LvalueRef::bind(a))).as_ptr() as *const i32)),
        &(*((get_41(LvalueRef::bind(b))).as_ptr() as *const i32)),
    )));
}
pub unsafe fn __cpp2rust_variant_compare_47(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.as_ptr() as *const std_variant_int__double_;
    let b = b.as_ptr() as *const std_variant_int__double_;
    {}
    return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
        &(*((get_40(LvalueRef::bind(a))).as_ptr() as *const f64)),
        &(*((get_40(LvalueRef::bind(b))).as_ptr() as *const f64)),
    ));
}
pub unsafe fn operator_cmp_48(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.as_ptr() as *const std_variant_int__double_;
    let b = b.as_ptr() as *const std_variant_int__double_;
    if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__double_::index(LvalueRef::bind(&raw const (*b))))
    {
        return libcc2rs::PartialOrdering::from(libcc2rs::StrongOrdering::from(
            std::cmp::Ord::cmp(
                &((std_variant_int__double_::index(LvalueRef::bind(&raw const (*a))))
                    .wrapping_add(1_usize)),
                &((std_variant_int__double_::index(LvalueRef::bind(&raw const (*b))))
                    .wrapping_add(1_usize)),
            ),
        ));
    }
    if std_variant_int__double_::valueless_by_exception(LvalueRef::bind(&raw const (*a))) {
        return libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_EQUAL);
    }
    return __cpp2rust_variant_compare_46(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, std_variant_int__double_, |a| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        std_variant_int__double_::constructor_4_1(a, RvalueRef::bind(temporary!(__tmp_0 = 1)))
    });
    object!(b, std_variant_int__double_, |b| {
        temporary!(__tmp_1: f64 = ZeroInitialization::zero_init());
        std_variant_int__double_::constructor_4_2(b, RvalueRef::bind(temporary!(__tmp_1 = 2.5_f64)))
    });
    object!(c, std_variant_int__double_, |c| {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        std_variant_int__double_::constructor_4_1(c, RvalueRef::bind(temporary!(__tmp_2 = 3)))
    });
    {
        match (match (match ({
            let mut __tmp_6 = {
                libcc2rs::is_lt({
                    let _a: *const std_variant_int__double_ = &a;
                    operator_cmp_48(LvalueRef::bind(_a), LvalueRef::bind(&b))
                })
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_6);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(libcc2rs::is_gt({
                    let _a: *const std_variant_int__double_ = &c;
                    operator_cmp_48(LvalueRef::bind(_a), LvalueRef::bind(&a))
                }));
                &raw mut (*__tmp_5)
            }
        } as *mut Stream,)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(libcc2rs::is_lteq({
                    let _a: *const std_variant_int__double_ = &a;
                    operator_cmp_48(LvalueRef::bind(_a), LvalueRef::bind(&c))
                }));
                &raw mut (*__tmp_4)
            }
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put({
                    let _a: *const std_variant_int__double_ = &b;
                    let _b: *const std_variant_int__double_ = &b;
                    operator_eq_45(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut r: i64 = {
        temporary!(__tmp_7: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_7 = lambda!(
                    Generic,
                    {},
                    |mut x: f64| -> f64 {
                        return (x) * (2_f64);
                    },
                    |mut x: i32| -> i32 {
                        return (x) * (2);
                    }
                )
            );
            visit_42(RvalueRef::bind(&mut __tmp_7), LvalueRef::bind(&mut c))
        }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put(r);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    const _: () = assert!(
        true,
        "std::is_same_v<decltype(a <=> b), std::partial_ordering>"
    );;
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const variant_npos_4);
    std::cell::LazyCell::force(&*&raw const __trivial_5);
    std::cell::LazyCell::force(&*&raw const __copies_8);
    std::cell::LazyCell::force(&*&raw const __moves_11);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_14);
    std::cell::LazyCell::force(&*&raw const __move_assigns_17);
    std::cell::LazyCell::force(&*&raw const variant_size_v_20);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_7);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_6);
}
