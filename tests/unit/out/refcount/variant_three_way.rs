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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
pub fn __invoke_2(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(f64) -> f64>(0)
                .call(args.read())
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(i32) -> i32>(1)
                .call(args.read())
        };
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static variant_npos_4: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__double_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__double_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_variant_int__double_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__double_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static __trivial_5: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_8: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_11: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_14: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_17: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_int__double_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_variant_storage_true__int__double_,
}
impl std_variant_int__double_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int__double_::valueless_by_exception(LvalueRef::bind(this.clone()))
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
}
thread_local!(
    pub static variant_size_v_20: Value<usize> = Rc::new(RefCell::new((2 as u64) as usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_7: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_6: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_true__int__double_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__int__double_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__int__double_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__int__double_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_true__int__double_ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__int__double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__double_::construct_1(
            std___cpp2rust_union_true__int__double_::rest(this.clone()),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__int__double_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__int__double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__double_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__int__double_ {}
impl std___cpp2rust_union_true__double_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__double_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__double_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__double_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__double_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__double_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true_ {}
pub fn __cpp2rust_alternative_32(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_33(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__double_::rest(all.clone())).clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_33(
    all: LvalueRef<Const<std___cpp2rust_union_true__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__double_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_34(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__double_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__int__double_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_35(
    all: LvalueRef<std___cpp2rust_union_true__int__double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_36(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__double_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_36(
    all: LvalueRef<std___cpp2rust_union_true__double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__double_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_37(
    all: LvalueRef<std___cpp2rust_union_true__int__double_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__int__double_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__double_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__double_::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_true__int__double_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__double_::construct_2(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(1_u64 as u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true__int__double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __all: std___cpp2rust_union_true__int__double_,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__double_ {}
impl std_variant_int__double_ {}
impl std_variant_int__double_ {}
pub fn get_38(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<f64> {
    let v = v.as_pointer();
    if ({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_35(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_39(v: LvalueRef<std_variant_int__double_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    if ({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_37(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_40(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    if ({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_32(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_41(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if ({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_34(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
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
        return {
            std___cpp2rust_visitor_long__1_::visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
    }
    pub fn visit_from_2_0_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if ({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_long__1_::visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_39 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
    pub fn visit_from_2_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__double_>,
    ) -> i64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        return {
            std___cpp2rust_visitor_long__0_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_38 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_long__0_ {}
impl std___cpp2rust_visitor_long__0_ {
    pub fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) -> i64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                __invoke_2(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            }) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_class__lambda_at_variant_three_way_cpp_12_29__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) -> i64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                __invoke_3(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            }) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn visit_42(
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
    return {
        std___cpp2rust_visitor_long__1_::visit_1_class__lambda_at_variant_three_way_cpp_12_29__class_std_variant_int__double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    };
}
pub fn __cpp2rust_variant_equal_43(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if ({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) }) != (0_u64 as usize) {
            return {
                __cpp2rust_variant_equal_44(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            };
        }
    }
    return {
        ({ get_41(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ get_41(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    };
}
pub fn __cpp2rust_variant_equal_44(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return {
        ({ get_40(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ get_40(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    };
}
pub fn operator_eq_45(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if { { std_variant_int__double_::index(LvalueRef::bind((a).clone())) } } != {
        { std_variant_int__double_::index(LvalueRef::bind((b).clone())) }
    } {
        return false;
    }
    return ({ std_variant_int__double_::valueless_by_exception(LvalueRef::bind((a).clone())) })
        || ({
            __cpp2rust_variant_equal_43(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
}
pub fn __cpp2rust_variant_compare_46(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if ({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) }) != (0_u64 as usize) {
            return {
                __cpp2rust_variant_compare_47(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            };
        }
    }
    return libcc2rs::PartialOrdering::from(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(({ get_41(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()),
        &(({ get_41(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()),
    )));
}
pub fn __cpp2rust_variant_compare_47(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
        &(({ get_40(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()),
        &(({ get_40(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()),
    ));
}
pub fn operator_cmp_48(
    a: LvalueRef<Const<std_variant_int__double_>>,
    b: LvalueRef<Const<std_variant_int__double_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    if { { std_variant_int__double_::index(LvalueRef::bind((a).clone())) } } != {
        { std_variant_int__double_::index(LvalueRef::bind((b).clone())) }
    } {
        return libcc2rs::PartialOrdering::from(libcc2rs::StrongOrdering::from(
            std::cmp::Ord::cmp(
                &(({ std_variant_int__double_::index(LvalueRef::bind((a).clone())) })
                    .wrapping_add(1_usize)),
                &(({ std_variant_int__double_::index(LvalueRef::bind((b).clone())) })
                    .wrapping_add(1_usize)),
            ),
        ));
    }
    if { std_variant_int__double_::valueless_by_exception(LvalueRef::bind((a).clone())) } {
        return libcc2rs::PartialOrdering::from({
            *libcc2rs::strong_ordering_equal().upgrade().deref()
        });
    }
    return {
        __cpp2rust_variant_compare_46(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, std_variant_int__double_, |a| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__double_::constructor_4_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(1)))),
        )
    });
    object!(b, std_variant_int__double_, |b| {
        temporary!(__tmp_1: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__double_::constructor_4_2(
            b.clone(),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(2.5_f64)))),
        )
    });
    object!(c, std_variant_int__double_, |c| {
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
                            libcc2rs::is_lt({
                                operator_cmp_48(
                                    LvalueRef::bind(a.as_pointer()),
                                    LvalueRef::bind(b.as_pointer()),
                                )
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                        libcc2rs::cout()
                    },
                    {
                        libcc2rs::is_gt({
                            operator_cmp_48(
                                LvalueRef::bind(c.as_pointer()),
                                LvalueRef::bind(a.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_5, mut __tmp_7) => {
                        __tmp_5.with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                        (__tmp_5).clone()
                    }
                },
                {
                    libcc2rs::is_lteq({
                        operator_cmp_48(
                            LvalueRef::bind(a.as_pointer()),
                            LvalueRef::bind(c.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_4, mut __tmp_8) => {
                    __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                    (__tmp_4).clone()
                }
            },
            {
                {
                    operator_eq_45(
                        LvalueRef::bind(b.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                }
            },
        ) {
            (__tmp_3, mut __tmp_9) => {
                __tmp_3.with_mut(|__v: &mut Stream| __v.put(__tmp_9));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let mut r: i64 = {
        temporary!(__tmp_10: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_10 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |mut x: f64| -> f64 {
                        return x * 2_f64;
                    },
                    |mut x: i32| -> i32 {
                        return x * 2;
                    }
                )))
            );
            visit_42(
                RvalueRef::bind(__tmp_10.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        }
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(r));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    const _: () = assert!(
        true,
        "std::is_same_v<decltype(a <=> b), std::partial_ordering>"
    );;
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = variant_npos_4.with(|_| ());
    let _ = __trivial_5.with(|_| ());
    let _ = __copies_8.with(|_| ());
    let _ = __moves_11.with(|_| ());
    let _ = __copy_assigns_14.with(|_| ());
    let _ = __move_assigns_17.with(|_| ());
    let _ = variant_size_v_20.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_7.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_6.with(|_| ());
}
