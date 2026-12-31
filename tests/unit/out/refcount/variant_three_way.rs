extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub fn __invoke_0(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(f64) -> f64>(0)
                .call((args.read()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(i32) -> i32>(1)
                .call((args.read()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::shared_static!(
    pub static variant_npos_2: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
impl std_variant_int__double_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__double_>::default());
        field!(this, index_).write((0_u64 as usize));
        ({ __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc((value.read())));
    }
}
impl std_variant_int__double_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__double_>::default());
        field!(this, index_).write((1_u64 as usize));
        ({
            __cpp2rust_alternative_4(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc((value.read())));
    }
}
libcc2rs::shared_static!(
    static __copies_5: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_8: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_11: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_14: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_int__double_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__int__double_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_int__double_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.index_) == (18446744073709551615 as usize));
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                ({ std_variant_int__double_::__destroy_20_1(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_4(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_4(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<f64>::null());
            } else {
                ({ std_variant_int__double_::__destroy_20_2(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std_variant_int__double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_variant_int__double_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
libcc2rs::shared_static!(
    pub static variant_size_v_17: Value<usize> = Rc::new(RefCell::new(((2 as u64) as usize)));
);
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__int__double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__double_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_1__double_>
    for std___cpp2rust_alternatives_0__int__double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__double_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__double_>
    for std___cpp2rust_alternatives_1__double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__double_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__int__double_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__double_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__int__double_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__double_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__double_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__double_>(offset_of_field!(
                std___cpp2rust_alternatives_1__double_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__int__double_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__double_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_0__int__double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__double_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__double_ {
                __base: <std___cpp2rust_alternatives_1__double_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__double_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<f64>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__double_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__double_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__double_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__double_>(offset_of_field!(
                std___cpp2rust_alternatives_1__double_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__double_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__double_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<f64>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std___cpp2rust_alternatives_2_ {}
impl std___cpp2rust_alternatives_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        { std___cpp2rust_alternatives_2_ {} }
    }
}
pub fn __cpp2rust_alternative_3(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__double_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_4(
    all: LvalueRef<std___cpp2rust_alternatives_1__double_>,
) -> LvalueRef<Ptr<f64>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_19(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__double_>>,
) -> Ptr<i32> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_20(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__double_>>,
) -> Ptr<f64> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
impl std_variant_int__double_ {}
impl std_variant_int__double_ {}
pub fn get_21(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    if (({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(v, __all))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_22(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<f64> {
    let v = v.as_pointer();
    if (({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_4(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_23(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if (({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(({ __cpp2rust_alternative_19(LvalueRef::bind(field_ptr!(v, __all))) }));
}
pub fn get_24(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    if (({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_20(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base))) }),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_long__1_ {}
impl std___cpp2rust_visitor_long__1_ {
    pub fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        return ({
            std___cpp2rust_visitor_long__1_::visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        });
    }
    pub fn visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize))
            {
                return ({
                    std___cpp2rust_visitor_long__1_::visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
            }
        }
        return ({
            std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_21 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
    pub fn visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        return ({
            std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_22 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_long__0_ {}
impl std___cpp2rust_visitor_long__0_ {
    pub fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) -> i64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return (({
                __invoke_1(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            }) as i64);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) -> i64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return (({
                __invoke_0(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            }) as i64);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn visit_25(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<std_variant_int__double_>,
) -> i64 {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({ std_variant_int__double_::valueless_by_exception(LvalueRef::bind((variants).clone())) })
        || (false)
    {
        std::process::abort();
    }
    return ({
        std___cpp2rust_visitor_long__1_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
}
pub fn __cpp2rust_variant_equal_26(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) }) != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_equal_27(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_23(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } == {
        (({ get_23(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_equal_27(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return ({
        (({ get_24(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } == {
        (({ get_24(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn operator_eq_28(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) }) } != {
        ({ std_variant_int__double_::index(LvalueRef::bind((b).clone())) })
    }) {
        return false;
    }
    return ({ std_variant_int__double_::valueless_by_exception(LvalueRef::bind((a).clone())) })
        || ({
            __cpp2rust_variant_equal_26(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
}
pub fn __cpp2rust_variant_compare_29(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) }) != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_compare_30(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return libcc2rs::PartialOrdering::from(
        (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ get_23(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()),
            &(({ get_23(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()),
        ))),
    );
}
pub fn __cpp2rust_variant_compare_30(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
        &(({ get_24(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()),
        &(({ get_24(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()),
    ));
}
pub fn operator_cmp_31(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) }) } != {
        ({ std_variant_int__double_::index(LvalueRef::bind((b).clone())) })
    }) {
        return libcc2rs::PartialOrdering::from(
            (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &(({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) })
                    .wrapping_add(1_usize)),
                &(({ std_variant_int__double_::index(LvalueRef::bind((b).clone())) })
                    .wrapping_add(1_usize)),
            ))),
        );
    }
    if ({ std_variant_int__double_::valueless_by_exception(LvalueRef::bind((a).clone())) }) {
        return libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_equal().upgrade().deref()) }),
        );
    }
    return ({
        __cpp2rust_variant_compare_29(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, (std_variant_int__double_), |a| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__double_::constructor_4_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(1)))),
        )
    });
    object!(b, (std_variant_int__double_), |b| {
        temporary!(__tmp_1: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__double_::constructor_4_2(
            b.clone(),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(2.5_f64)))),
        )
    });
    object!(c, (std_variant_int__double_), |c| {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__double_::constructor_4_1(
            c.clone(),
            RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(3)))),
        )
    });
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_6 = {
                            (libcc2rs::is_lt(
                                ({
                                    operator_cmp_31(
                                        LvalueRef::bind(a.as_pointer()),
                                        LvalueRef::bind(b.as_pointer()),
                                    )
                                }),
                            ))
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                        libcc2rs::cout()
                    },
                    {
                        (libcc2rs::is_gt(
                            ({
                                operator_cmp_31(
                                    LvalueRef::bind(c.as_pointer()),
                                    LvalueRef::bind(a.as_pointer()),
                                )
                            }),
                        ))
                    },
                ) {
                    (__tmp_5, mut __tmp_7) => {
                        __tmp_5.with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                        (__tmp_5).clone()
                    }
                },
                {
                    (libcc2rs::is_lteq(
                        ({
                            operator_cmp_31(
                                LvalueRef::bind(a.as_pointer()),
                                LvalueRef::bind(c.as_pointer()),
                            )
                        }),
                    ))
                },
            ) {
                (__tmp_4, mut __tmp_8) => {
                    __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
                    (__tmp_4).clone()
                }
            },
            {
                ({
                    operator_eq_28(
                        LvalueRef::bind(b.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                })
            },
        ) {
            (__tmp_3, mut __tmp_9) => {
                __tmp_3.with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut r: i64 = {
        temporary!(__tmp_10: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_10 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |mut x: f64| -> f64 {
                        return (x * 2_f64);
                    },
                    |mut x: i32| -> i32 {
                        return (x * 2);
                    }
                )))
            );
            visit_25(
                RvalueRef::bind(__tmp_10.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((r)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    const _: () = assert!(
        true,
        "std::is_same_v<decltype(a <=> b), std::partial_ordering>"
    );;
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_variant_int__double_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__double_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__double_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__double_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = variant_npos_2.with(|_| ());
    let _ = __copies_5.with(|_| ());
    let _ = __moves_8.with(|_| ());
    let _ = __copy_assigns_11.with(|_| ());
    let _ = __move_assigns_14.with(|_| ());
    let _ = variant_size_v_17.with(|_| ());
}
