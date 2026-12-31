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
pub unsafe fn __invoke_0(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) -> f64 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut f64);
    {
        return (*f).spec::<fn(f64) -> f64>(0).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).spec::<fn(i32) -> i32>(1).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut variant_npos_2: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
impl std_variant_int__double_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__double_>::default());
        (&raw mut (*this).index_).write((0_u64 as usize));
        (*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all))).as_ptr()
            as *mut *mut i32)) = (Box::leak(Box::new((*value))) as *mut i32);
    }
}
impl std_variant_int__double_ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<f64>) {
        let value = (value.as_ptr() as *mut f64);
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__double_>::default());
        (&raw mut (*this).index_).write((1_u64 as usize));
        (*((__cpp2rust_alternative_4(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut f64)) = (Box::leak(Box::new((*value))) as *mut f64);
    }
}
static mut __copies_5: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __moves_8: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_11: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_14: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_variant_int__double_ {
    pub __all: std___cpp2rust_alternatives_0__int__double_,
    index_: usize,
}
impl std_variant_int__double_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_variant_int__double_);
        return (((*this).index_) == (18446744073709551615 as usize));
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_variant_int__double_);
        return (*this).index_;
    }
    unsafe fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__double_);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p = (*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut *mut i32));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = std::ptr::null_mut();
            } else {
                std_variant_int__double_::__destroy_20_1(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__double_);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p =
                        (*((__cpp2rust_alternative_4(LvalueRef::bind(&mut (*this).__all.__base)))
                            .as_ptr() as *mut *mut f64));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_4(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut f64)) = std::ptr::null_mut();
            } else {
                std_variant_int__double_::__destroy_20_2(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__double_);
        {}
    }
}
impl Destructible for std_variant_int__double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__double_);
        std_variant_int__double_::__destroy_20_0(LvalueRef::bind(this));
    }
}
pub static mut variant_size_v_17: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { ((2 as u64) as usize) });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__int__double_ {
    pub __base: std___cpp2rust_alternatives_1__double_,
    pub value: *mut i32,
}
impl Upcast<std___cpp2rust_alternatives_1__double_>
    for std___cpp2rust_alternatives_0__int__double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__int__double_,
    ) -> *mut std___cpp2rust_alternatives_1__double_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_1__double_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__double_>
    for std___cpp2rust_alternatives_1__double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_1__double_,
    ) -> *mut std___cpp2rust_alternatives_0__int__double_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_0__int__double_, __base)
            as *mut std___cpp2rust_alternatives_0__int__double_)
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__int__double_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__int__double_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__double_> for std___cpp2rust_alternatives_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_0__int__double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_alternatives_0__int__double_,
            __base.__base
        ) as *mut std___cpp2rust_alternatives_0__int__double_)
    }
}
impl std___cpp2rust_alternatives_0__int__double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__double_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_0__int__double_ {
                __base: <std___cpp2rust_alternatives_1__double_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__double_ {
    pub __base: std___cpp2rust_alternatives_2_,
    pub value: *mut f64,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__double_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_1__double_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_1__double_> for std___cpp2rust_alternatives_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_1__double_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_1__double_, __base)
            as *mut std___cpp2rust_alternatives_1__double_)
    }
}
impl std___cpp2rust_alternatives_1__double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__double_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_1__double_ {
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
pub unsafe fn __cpp2rust_alternative_3(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__double_>,
) -> LvalueRef<*mut i32> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_0__int__double_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_4(
    all: LvalueRef<std___cpp2rust_alternatives_1__double_>,
) -> LvalueRef<*mut f64> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_1__double_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_19(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__double_>>,
) -> *mut i32 {
    let all = (all.as_ptr() as *const std___cpp2rust_alternatives_0__int__double_);
    return (*all).value;
}
pub unsafe fn __cpp2rust_alternative_20(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__double_>>,
) -> *mut f64 {
    let all = (all.as_ptr() as *const std___cpp2rust_alternatives_1__double_);
    return (*all).value;
}
impl std_variant_int__double_ {}
impl std_variant_int__double_ {}
pub unsafe fn get_21(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<i32> {
    let v = (v.as_ptr() as *mut std_variant_int__double_);
    if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_3(LvalueRef::bind(&mut (*v).__all))).as_ptr()
            as *mut *mut i32))),
    );
}
pub unsafe fn get_22(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<f64> {
    let v = (v.as_ptr() as *mut std_variant_int__double_);
    if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_4(LvalueRef::bind(&mut (*v).__all.__base))).as_ptr()
            as *mut *mut f64))),
    );
}
pub unsafe fn get_23(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<i32>> {
    let v = (v.as_ptr() as *const std_variant_int__double_);
    if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(&(*__cpp2rust_alternative_19(LvalueRef::bind(&(*v).__all))));
}
pub unsafe fn get_24(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = (v.as_ptr() as *const std_variant_int__double_);
    if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(&(*__cpp2rust_alternative_20(LvalueRef::bind(&(*v).__all.__base))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_long__1_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_long__1_ {
    pub unsafe fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_int__double_);
        return std___cpp2rust_visitor_long__1_::visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_int__double_);
        {
            if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize))
            {
                return std___cpp2rust_visitor_long__1_::visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
            }
        }
        return std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_21 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32 ) ) , ) ;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let v = (v.as_ptr() as *mut std_variant_int__double_);
        {}
        return std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( ((get_22 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut f64 ) ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_long__0_ {
    __empty: u8,
}
impl std___cpp2rust_visitor_long__0_ {
    pub unsafe fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) -> i64 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args = (args.as_ptr() as *mut i32);
        {
            return (__invoke_1(RvalueRef::bind(f), LvalueRef::bind(args)) as i64);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) -> i64 {
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let args = (args.as_ptr() as *mut f64);
        {
            return (__invoke_0(RvalueRef::bind(f), LvalueRef::bind(args)) as i64);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn visit_25(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<std_variant_int__double_>,
) -> i64 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let variants = (variants.as_ptr() as *mut std_variant_int__double_);
    if (std_variant_int__double_::valueless_by_exception(LvalueRef::bind(&raw const (*variants))))
        || (false)
    {
        std::process::abort();
    }
    return std___cpp2rust_visitor_long__1_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
}
pub unsafe fn __cpp2rust_variant_equal_26(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__double_);
    let b = (b.as_ptr() as *const std_variant_int__double_);
    {
        if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*a)))) != (0_u64 as usize))
        {
            return __cpp2rust_variant_equal_27(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return ((*((get_23(LvalueRef::bind(a))).as_ptr() as *const i32))
        == (*((get_23(LvalueRef::bind(b))).as_ptr() as *const i32)));
}
pub unsafe fn __cpp2rust_variant_equal_27(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__double_);
    let b = (b.as_ptr() as *const std_variant_int__double_);
    {}
    return ((*((get_24(LvalueRef::bind(a))).as_ptr() as *const f64))
        == (*((get_24(LvalueRef::bind(b))).as_ptr() as *const f64)));
}
pub unsafe fn operator_eq_28(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_variant_int__double_);
    let b = (b.as_ptr() as *const std_variant_int__double_);
    if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__double_::index(LvalueRef::bind(&raw const (*b)))))
    {
        return false;
    }
    return (std_variant_int__double_::valueless_by_exception(LvalueRef::bind(&raw const (*a))))
        || (__cpp2rust_variant_equal_26(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn __cpp2rust_variant_compare_29(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = (a.as_ptr() as *const std_variant_int__double_);
    let b = (b.as_ptr() as *const std_variant_int__double_);
    {
        if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*a)))) != (0_u64 as usize))
        {
            return __cpp2rust_variant_compare_30(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return libcc2rs::PartialOrdering::from(
        (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(*((get_23(LvalueRef::bind(a))).as_ptr() as *const i32)),
            &(*((get_23(LvalueRef::bind(b))).as_ptr() as *const i32)),
        ))),
    );
}
pub unsafe fn __cpp2rust_variant_compare_30(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = (a.as_ptr() as *const std_variant_int__double_);
    let b = (b.as_ptr() as *const std_variant_int__double_);
    {}
    return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
        &(*((get_24(LvalueRef::bind(a))).as_ptr() as *const f64)),
        &(*((get_24(LvalueRef::bind(b))).as_ptr() as *const f64)),
    ));
}
pub unsafe fn operator_cmp_31(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = (a.as_ptr() as *const std_variant_int__double_);
    let b = (b.as_ptr() as *const std_variant_int__double_);
    if ((std_variant_int__double_::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__double_::index(LvalueRef::bind(&raw const (*b)))))
    {
        return libcc2rs::PartialOrdering::from(
            (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &((std_variant_int__double_::index(LvalueRef::bind(&raw const (*a))))
                    .wrapping_add(1_usize)),
                &((std_variant_int__double_::index(LvalueRef::bind(&raw const (*b))))
                    .wrapping_add(1_usize)),
            ))),
        );
    }
    if std_variant_int__double_::valueless_by_exception(LvalueRef::bind(&raw const (*a))) {
        return libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
    }
    return __cpp2rust_variant_compare_29(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, (std_variant_int__double_), |a| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        std_variant_int__double_::constructor_4_1(a, RvalueRef::bind(temporary!(__tmp_0 = 1)))
    });
    object!(b, (std_variant_int__double_), |b| {
        temporary!(__tmp_1: f64 = ZeroInitialization::zero_init());
        std_variant_int__double_::constructor_4_2(b, RvalueRef::bind(temporary!(__tmp_1 = 2.5_f64)))
    });
    object!(c, (std_variant_int__double_), |c| {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        std_variant_int__double_::constructor_4_1(c, RvalueRef::bind(temporary!(__tmp_2 = 3)))
    });
    {
        match ((match ((match (({
            let mut __tmp_6 = {
                (libcc2rs::is_lt(
                    ({
                        let _a: *const std_variant_int__double_ = &a;
                        operator_cmp_31(LvalueRef::bind(_a), LvalueRef::bind(&b))
                    }),
                ))
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_6));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(
                    (libcc2rs::is_gt(
                        ({
                            let _a: *const std_variant_int__double_ = &c;
                            operator_cmp_31(LvalueRef::bind(_a), LvalueRef::bind(&a))
                        }),
                    )),
                );
                &raw mut (*__tmp_5)
            }
        } as *mut Stream),)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(
                    (libcc2rs::is_lteq(
                        ({
                            let _a: *const std_variant_int__double_ = &a;
                            operator_cmp_31(LvalueRef::bind(_a), LvalueRef::bind(&c))
                        }),
                    )),
                );
                &raw mut (*__tmp_4)
            }
        } as *mut Stream),)
        {
            (__tmp_3,) => {
                (*__tmp_3).put(
                    ({
                        let _a: *const std_variant_int__double_ = &b;
                        let _b: *const std_variant_int__double_ = &b;
                        operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut r: i64 = {
        temporary!(__tmp_7: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_7 = lambda!(
                    Generic,
                    {},
                    |mut x: f64| -> f64 {
                        return ((x) * (2_f64));
                    },
                    |mut x: i32| -> i32 {
                        return ((x) * (2));
                    }
                )
            );
            visit_25(RvalueRef::bind(&mut __tmp_7), LvalueRef::bind(&mut c))
        })
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put((r));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    const _: () = assert!(
        true,
        "std::is_same_v<decltype(a <=> b), std::partial_ordering>"
    );;
    0
}
impl CopyAssignable for std_variant_int__double_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__double_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__double_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__double_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut variant_npos_2);
    libcc2rs::LazyStatic::get(&raw mut __copies_5);
    libcc2rs::LazyStatic::get(&raw mut __moves_8);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_11);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_14);
    libcc2rs::LazyStatic::get(&raw mut variant_size_v_17);
}
