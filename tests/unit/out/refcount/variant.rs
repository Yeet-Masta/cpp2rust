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
pub fn __invoke_0(f: RvalueRef<Area>, args: LvalueRef<Circle>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            Area::operator_call_1(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ ((*f.upgrade().deref()).__base).clone() }).call((args.read())) });
        return;
    }
}
pub fn __invoke_2(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<i32>)>(0)
                .call(LvalueRef::bind((args).clone()))
        });
        return;
    }
}
pub fn __invoke_3(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ ((*f.upgrade().deref()).__base).clone() }).call((args.read())) });
        return;
    }
}
pub fn __invoke_4(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Circle>>) -> i32>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(f: RvalueRef<Area>, args: LvalueRef<Sq>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            Area::operator_call_2(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<f64>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ ((*f.upgrade().deref()).__base_2).clone() }).call((args.read())) });
        return;
    }
}
pub fn __invoke_7(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<Vec<i8>>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ ((*f.upgrade().deref()).__base_1).clone() }).call(LvalueRef::bind((args).clone())) });
        return;
    }
}
pub fn __invoke_8(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<f64>)>(1)
                .call(LvalueRef::bind((args).clone()))
        });
        return;
    }
}
pub fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Vec<i8>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Vec<i8>>)>(2)
                .call(LvalueRef::bind((args).clone()))
        });
        return;
    }
}
pub fn __invoke_10(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<f64>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ ((*f.upgrade().deref()).__base_2).clone() }).call((args.read())) });
        return;
    }
}
pub fn __invoke_11(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<Vec<i8>>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ ((*f.upgrade().deref()).__base_1).clone() }).call(LvalueRef::bind((args).clone())) });
        return;
    }
}
pub fn __invoke_12(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Sq>>) -> i32>(1)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_13(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Circle>>) -> i32>(2)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_14(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Sq>>) -> i32>(3)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        });
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::shared_static!(
    pub static variant_npos_15: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_monostate {}
impl std_variant_Circle__Sq_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<Circle>) {
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__Circle__Sq_>::default());
        field!(this, index_).write((0_u64 as usize));
        let __rhs = Ptr::alloc((*value.upgrade().deref()));
        ({ __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(__rhs);
    }
}
impl std_variant_Circle__Sq_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<Sq>) {
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__Circle__Sq_>::default());
        field!(this, index_).write((1_u64 as usize));
        let __rhs = Ptr::alloc((*value.upgrade().deref()));
        ({
            __cpp2rust_alternative_17(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
    }
}
libcc2rs::shared_static!(
    static __copies_18: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_21: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_24: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_27: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_Circle__Sq_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__Circle__Sq_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_Circle__Sq_ {
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_variant_Circle__Sq_>) {
        let other = other.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__Circle__Sq_>::default());
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_Circle__Sq_::__move_22_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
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
                (({ __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<Circle>::null());
            } else {
                ({ std_variant_Circle__Sq_::__destroy_20_1(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_17(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_17(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<Sq>::null());
            } else {
                ({ std_variant_Circle__Sq_::__destroy_20_2(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
    fn __move_22_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_Circle__Sq_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (*(({ __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .upgrade()
                    .deref()),
                );
                ({ __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_Circle__Sq_::__move_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_Circle__Sq_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (*(({
                        __cpp2rust_alternative_17(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .upgrade()
                    .deref()),
                );
                ({
                    __cpp2rust_alternative_17(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_Circle__Sq_::__move_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_Circle__Sq_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl Destructible for std_variant_Circle__Sq_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_variant_Circle__Sq_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
impl std_variant_int__std_basic_string_char___double_ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>::default(),
        );
        field!(this, index_).write(0_usize);
        ({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(0_i32));
    }
}
libcc2rs::shared_static!(
    static __copies_31: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __moves_35: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __copy_assigns_39: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
libcc2rs::shared_static!(
    static __move_assigns_43: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_variant_int__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __all: std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
    #[offset(24)]
    index_: usize,
}
impl std_variant_int__std_basic_string_char___double_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let other = other.const_cast();
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>::default(),
        );
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_int__std_basic_string_char___double_::__copy_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let other = other.as_pointer();
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>::default(),
        );
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_int__std_basic_string_char___double_::__move_22_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.index_) == (18446744073709551615 as usize));
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ this.with(|__s| __s.index_) } == { other.with(|__s| __s.index_) }) {
            ({
                std_variant_int__std_basic_string_char___double_::__swap_26_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            object!(
                moved,
                std_variant_int__std_basic_string_char___double_::constructor_3(RvalueRef::bind(
                    (other).clone()
                ))
            );
            ({
                std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                    (other).clone(),
                ))
            });
            ({
                std_variant_int__std_basic_string_char___double_::__move_22_0(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            });
            field!(other, index_).write(this.with(|__s| __s.index_));
            ({
                std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                    this.clone(),
                ))
            });
            ({
                std_variant_int__std_basic_string_char___double_::__move_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(moved.as_pointer()),
                )
            });
            field!(this, index_).write({ (*moved.borrow()).index_ });
        }
    }
    pub fn operator_assign_12_const_char__ref_arr6arr_0_1_0(
        this: LvalueRef<Self>,
        value: Ptr<i8>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_pointer();
        if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
            match (
                (({
                    __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read()),
                { (value).clone() },
            ) {
                (__tmp_0, mut __tmp_1) => {
                    let __s = (__tmp_1).to_c_bytes();
                    __tmp_0.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                }
            };
        } else {
            {
                temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new({
                            let mut __bytes = (value).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std_variant_int__std_basic_string_char___double_::emplace_13_1_class_std_basic_string_char__0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , )
                })
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_12_double_0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (this.with(|__s| __s.index_) == (2_u64 as usize)) {
            (({
                __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                    field_ptr!(field_ptr!(this, __all), __base),
                    __base
                )))
            })
            .as_pointer()
            .read())
            .write((value.read()));
        } else {
            ({
                std_variant_int__std_basic_string_char___double_::emplace_13_2_double_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_12_int_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
            (({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read())
            .write((value.read()));
        } else {
            ({
                std_variant_int__std_basic_string_char___double_::emplace_13_0_int_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_13_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                this.clone(),
            ))
        });
        ({
            __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc(
            args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        ));
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    pub fn emplace_13_2_double_0(this: LvalueRef<Self>, args: RvalueRef<f64>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                this.clone(),
            ))
        });
        ({
            __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(this, __all), __base),
                __base
            )))
        })
        .as_pointer()
        .write(Ptr::alloc((args.read())));
        field!(this, index_).write((2_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                    field_ptr!(field_ptr!(this, __all), __base),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    pub fn emplace_13_0_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                this.clone(),
            ))
        });
        ({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc((args.read())));
        field!(this, index_).write((0_u64 as usize));
        return LvalueRef::bind(
            (({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read()),
        );
    }
    pub fn emplace_13_1_int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        ({
            std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                this.clone(),
            ))
        });
        ({
            __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc(
            vec![(args_1.read()); ((args_0.read()) as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        ));
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    pub fn emplace_15_class_std_basic_string_char__int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return LvalueRef::bind(
            ({
                std_variant_int__std_basic_string_char___double_::emplace_13_1_int_char_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args_0).clone()),
                    RvalueRef::bind((args_1).clone()),
                )
            })
            .as_pointer(),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__destroy_20_1(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                {
                    let __p = (({
                        __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read());
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ({
                    __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<Vec<i8>>::null());
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__destroy_20_2(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (2_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(this, __all), __base),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(this, __all), __base),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<f64>::null());
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__destroy_20_3(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
        }
    }
    fn __destroy_20_3(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
    fn __copy_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (({ __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(other, __all))) })
                        .read()),
                );
                ({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__copy_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __copy_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (*({
                        __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .upgrade()
                    .deref())
                    .clone(),
                );
                ({
                    __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__copy_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __copy_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) == (2_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (({
                        __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                            field_ptr!(field_ptr!(other, __all), __base),
                            __base
                        )))
                    })
                    .read()),
                );
                ({
                    __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(this, __all), __base),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__copy_21_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __copy_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    ((({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .read()),
                );
                ({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__move_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (({
                        __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
                ({
                    __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__move_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (2_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    ((({
                        __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                            field_ptr!(field_ptr!(other, __all), __base),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .read()),
                );
                ({
                    __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(this, __all), __base),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__move_22_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __swap_26_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                swap(
                    (({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(this, __all))) })
                        .as_pointer()
                        .read())
                    .bind_lvalue(),
                    (({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .bind_lvalue(),
                );
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__swap_26_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __swap_26_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                swap(
                    (({
                        __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .bind_lvalue(),
                );
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__swap_26_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __swap_26_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (2_u64 as usize)) {
                swap(
                    (({
                        __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                            field_ptr!(field_ptr!(this, __all), __base),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                            field_ptr!(field_ptr!(other, __all), __base),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .bind_lvalue(),
                );
            } else {
                ({
                    std_variant_int__std_basic_string_char___double_::__swap_26_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __swap_26_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl Destructible for std_variant_int__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_variant_int__std_basic_string_char___double_::__destroy_20_0(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
}
impl std_variant_std_monostate__int_ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, __all).write(<std___cpp2rust_alternatives_0__std_monostate__int_>::default());
        field!(this, index_).write(0_usize);
        ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(<std_monostate>::default()));
    }
}
libcc2rs::shared_static!(
    static __copies_53: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_55: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_57: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_59: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_std_monostate__int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__std_monostate__int_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_std_monostate__int_ {
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn operator_assign_12_int_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_std_monostate__int_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
            (({
                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read())
            .write((value.read()));
        } else {
            ({
                std_variant_std_monostate__int_::emplace_13_1_int_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_13_1_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({ std_variant_std_monostate__int_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        ({
            __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc((args.read())));
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<std_monostate>::null());
            } else {
                ({
                    std_variant_std_monostate__int_::__destroy_20_1(LvalueRef::bind(this.clone()))
                });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<i32>::null());
            } else {
                ({
                    std_variant_std_monostate__int_::__destroy_20_2(LvalueRef::bind(this.clone()))
                });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std_variant_std_monostate__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_variant_std_monostate__int_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
libcc2rs::shared_static!(
    pub static variant_size_v_62: Value<usize> = Rc::new(RefCell::new(((3 as u64) as usize)));
);
libcc2rs::shared_static!(
    pub static variant_size_v_64: Value<usize> = Rc::new(RefCell::new(((2 as u64) as usize)));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_count_66: Value<usize> = Rc::new(RefCell::new(
        ((false as usize) as usize).wrapping_add(
            (((true as usize) as usize)
                .wrapping_add((((false as usize) as usize).wrapping_add(0_usize) as usize))
                as usize),
        ),
    ));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_count_70: Value<usize> = Rc::new(RefCell::new(
        ((false as usize) as usize).wrapping_add(
            (((false as usize) as usize)
                .wrapping_add((((true as usize) as usize).wrapping_add(0_usize) as usize))
                as usize),
        ),
    ));
);
pub fn __cpp2rust_index_among_74() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_75() -> usize {
    {
        return (1_usize).wrapping_add((({ __cpp2rust_index_among_76() }) as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_76() -> usize {
    {
        return (1_usize).wrapping_add((({ __cpp2rust_index_among_77() }) as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_77() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_78() -> usize {
    {
        return (1_usize).wrapping_add((({ __cpp2rust_index_among_79() }) as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_79() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_alternatives_1__std_basic_string_char___double_,
    #[offset(16)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_1__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_1__std_basic_string_char___double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2__double_>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_alternatives_2__double_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_2__double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2__double_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_1__std_basic_string_char___double_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_3_>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_alternatives_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_3_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_2__double_>(offset_of_field!(
                std___cpp2rust_alternatives_2__double_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_1__std_basic_string_char___double_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__int__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__std_basic_string_char___double_ {
                __base: <std___cpp2rust_alternatives_1__std_basic_string_char___double_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_2__double_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<Vec<i8>>,
}
impl Upcast<std___cpp2rust_alternatives_2__double_>
    for std___cpp2rust_alternatives_1__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_alternatives_2__double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_2__double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2__double_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_1__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_3_>
    for std___cpp2rust_alternatives_1__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_alternatives_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_basic_string_char___double_>
    for std___cpp2rust_alternatives_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_3_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_2__double_>(offset_of_field!(
                std___cpp2rust_alternatives_2__double_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_1__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__std_basic_string_char___double_ {
                __base: <std___cpp2rust_alternatives_2__double_>::default(),
                value: Ptr::<Vec<i8>>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_2__double_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_3_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<f64>,
}
impl Upcast<std___cpp2rust_alternatives_3_> for std___cpp2rust_alternatives_2__double_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_2__double_>,
    ) -> Ptr<std___cpp2rust_alternatives_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_2__double_> for std___cpp2rust_alternatives_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_3_>,
    ) -> Ptr<std___cpp2rust_alternatives_2__double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_2__double_>(offset_of_field!(
                std___cpp2rust_alternatives_2__double_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_2__double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2__double_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_2__double_ {
                __base: <std___cpp2rust_alternatives_3_>::default(),
                value: Ptr::<f64>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std___cpp2rust_alternatives_3_ {}
impl std___cpp2rust_alternatives_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_3_ {
    fn default() -> Self {
        { std___cpp2rust_alternatives_3_ {} }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__Circle__Sq_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__Sq_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<Circle>,
}
impl Upcast<std___cpp2rust_alternatives_1__Sq_> for std___cpp2rust_alternatives_0__Circle__Sq_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__Circle__Sq_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__Sq_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__Circle__Sq_> for std___cpp2rust_alternatives_1__Sq_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__Sq_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__Circle__Sq_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__Circle__Sq_>(offset_of_field!(
                std___cpp2rust_alternatives_0__Circle__Sq_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__Circle__Sq_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__Circle__Sq_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__Circle__Sq_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__Circle__Sq_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__Sq_>(offset_of_field!(
                std___cpp2rust_alternatives_1__Sq_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__Circle__Sq_>(offset_of_field!(
                std___cpp2rust_alternatives_0__Circle__Sq_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_0__Circle__Sq_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__Circle__Sq_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__Circle__Sq_ {
                __base: <std___cpp2rust_alternatives_1__Sq_>::default(),
                value: Ptr::<Circle>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__Sq_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Sq>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__Sq_ {
    fn upcast(__p: Ptr<std___cpp2rust_alternatives_1__Sq_>) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__Sq_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__Sq_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__Sq_>(offset_of_field!(
                std___cpp2rust_alternatives_1__Sq_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__Sq_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__Sq_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__Sq_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<Sq>::null(),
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
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__std_monostate__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__int_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_monostate>,
}
impl Upcast<std___cpp2rust_alternatives_1__int_>
    for std___cpp2rust_alternatives_0__std_monostate__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__std_monostate__int_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_monostate__int_>
    for std___cpp2rust_alternatives_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__int_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__std_monostate__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__std_monostate__int_>(offset_of_field!(
                std___cpp2rust_alternatives_0__std_monostate__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__std_monostate__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__std_monostate__int_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_monostate__int_>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__std_monostate__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__int_>(offset_of_field!(
                std___cpp2rust_alternatives_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__std_monostate__int_>(offset_of_field!(
                std___cpp2rust_alternatives_0__std_monostate__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_0__std_monostate__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__std_monostate__int_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__std_monostate__int_ {
                __base: <std___cpp2rust_alternatives_1__int_>::default(),
                value: Ptr::<std_monostate>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__int_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__int_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__int_>(offset_of_field!(
                std___cpp2rust_alternatives_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__int_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__int_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
pub fn __cpp2rust_alternative_30(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_47(
    all: LvalueRef<std___cpp2rust_alternatives_1__std_basic_string_char___double_>,
) -> LvalueRef<Ptr<Vec<i8>>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_48(
    all: LvalueRef<std___cpp2rust_alternatives_2__double_>,
) -> LvalueRef<Ptr<f64>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_16(
    all: LvalueRef<std___cpp2rust_alternatives_0__Circle__Sq_>,
) -> LvalueRef<Ptr<Circle>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_17(
    all: LvalueRef<std___cpp2rust_alternatives_1__Sq_>,
) -> LvalueRef<Ptr<Sq>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_52(
    all: LvalueRef<std___cpp2rust_alternatives_0__std_monostate__int_>,
) -> LvalueRef<Ptr<std_monostate>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_61(
    all: LvalueRef<std___cpp2rust_alternatives_1__int_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_49(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__std_basic_string_char___double_>>,
) -> Ptr<i32> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_50(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__std_basic_string_char___double_>>,
) -> Ptr<Vec<i8>> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_51(
    all: LvalueRef<Const<std___cpp2rust_alternatives_2__double_>>,
) -> Ptr<f64> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
impl std_variant_Circle__Sq_ {}
impl std_variant_Circle__Sq_ {}
impl std_variant_int__std_basic_string_char___double_ {}
impl std_variant_std_monostate__int_ {}
pub fn holds_alternative_80(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let v = v.const_cast();
    const _: () = assert!(true, "__cpp2rust_count<T, Ts...> == 1");;
    return ({
        ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
    } == { ({ __cpp2rust_index_among_75() }) });
}
pub fn get_81(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let v = v.as_pointer();
    if (({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (1_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({
            __cpp2rust_alternative_47(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base)))
        })
        .as_pointer()
        .read()),
    );
}
pub fn get_82(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Circle> {
    let v = v.as_pointer();
    if (({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(v, __all))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_83(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    if (({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (0_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(v, __all))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_84(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<f64> {
    let v = v.as_pointer();
    if (({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (2_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({
            __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(v, __all), __base),
                __base
            )))
        })
        .as_pointer()
        .read()),
    );
}
pub fn get_85(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Sq> {
    let v = v.as_pointer();
    if (({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({
            __cpp2rust_alternative_17(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base)))
        })
        .as_pointer()
        .read()),
    );
}
pub fn get_86(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let v = v.const_cast();
    if (({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (1_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base))) }),
    );
}
pub fn get_87(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if (({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (0_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(({ __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(v, __all))) }));
}
pub fn get_88(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    if (({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (2_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({
            __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(v, __all), __base),
                __base
            )))
        }),
    );
}
pub fn get_89(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_83(LvalueRef::bind((v).clone())) }).as_pointer());
}
pub fn get_90(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<f64> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_84(LvalueRef::bind((v).clone())) }).as_pointer());
}
pub fn get_91(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_81(LvalueRef::bind((v).clone())) }).as_pointer());
}
pub fn get_if_92(mut v: Ptr<std_variant_int__std_basic_string_char___double_>) -> Ptr<i32> {
    return if !((v).is_null()) {
        (({ __cpp2rust_alternative_30(LvalueRef::bind(field_ptr!(v, __all))) })
            .as_pointer()
            .read())
    } else {
        Ptr::<i32>::null()
    };
}
pub fn get_if_93(mut v: Ptr<std_variant_int__std_basic_string_char___double_>) -> Ptr<i32> {
    return ({ get_if_92(v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_double__1_ {}
impl std___cpp2rust_visitor_double__1_ {
    pub fn visit_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        return ({
            std___cpp2rust_visitor_double__1_::visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        });
    }
    pub fn visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize))
            {
                return ({
                    std___cpp2rust_visitor_double__1_::visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
            }
        }
        return ({
            std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Circle_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(({ get_82(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        });
    }
    pub fn visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        return ({
            std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Sq_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(({ get_85(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_double__0_ {}
impl std___cpp2rust_visitor_double__0_ {
    pub fn visit_1_struct_Area_struct_Circle_ref(
        f: RvalueRef<Area>,
        args: LvalueRef<Circle>,
    ) -> f64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                __invoke_0(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_struct_Area_struct_Sq_ref(f: RvalueRef<Area>, args: LvalueRef<Sq>) -> f64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                __invoke_5(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__1_ {}
impl std___cpp2rust_visitor_void__1_ {
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        ({
            std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        });
        return;
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        ({
            std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        });
        return;
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        ({
            std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        });
        return;
    }
    pub fn visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (0_u64 as usize))
            {
                ({
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_83 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
    pub fn visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (1_u64 as usize))
            {
                ({
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_81 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
    pub fn visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_84 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
    pub fn visit_from_2_0_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (0_u64 as usize))
            {
                ({
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(({ get_83(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        });
        return;
    }
    pub fn visit_from_2_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (1_u64 as usize))
            {
                ({
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_81 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
    pub fn visit_from_2_2_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__double_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(({ get_84(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        });
        return;
    }
    pub fn visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (0_u64 as usize))
            {
                ({
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_83 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
    pub fn visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (1_u64 as usize))
            {
                ({
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_81 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
    pub fn visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_84 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__0_ {}
impl std___cpp2rust_visitor_void__0_ {
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_1(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_7(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_6(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_2(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_9(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_8(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_3(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_11(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_10(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__2_ {}
impl std___cpp2rust_visitor_int__2_ {
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return ({
            std___cpp2rust_visitor_int__2_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        });
    }
    pub fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if (({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize))
            {
                return ({
                    std___cpp2rust_visitor_int__2_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                });
            }
        }
        return ({
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (( { get_82 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
    pub fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<std_variant_Circle__Sq_>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {}
        return ({
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (( { get_85 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__1_ {}
impl std___cpp2rust_visitor_int__1_ {
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return ({
            std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        });
    }
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return ({
            std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        });
    }
    pub fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if (({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize))
            {
                return ({
                    std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                });
            }
        }
        return ({
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (( { get_82 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
    pub fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {}
        return ({
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (( { get_85 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
    pub fn visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if (({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize))
            {
                return ({
                    std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                });
            }
        }
        return ({
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (( { get_82 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
    pub fn visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {}
        return ({
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (( { get_85 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__0_ {}
impl std___cpp2rust_visitor_int__0_ {
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return ({
                __invoke_13(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return ({
                __invoke_12(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Circle>,
        args_2: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return ({
                __invoke_4(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Circle>,
        args_2: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return ({
                __invoke_14(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn visit_94(f: RvalueRef<Area>, variants: LvalueRef<std_variant_Circle__Sq_>) -> f64 {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({ std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind((variants).clone())) })
        || (false)
    {
        std::process::abort();
    }
    return ({
        std___cpp2rust_visitor_double__1_::visit_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
}
pub fn visit_95(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({
        std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
            (variants).clone(),
        ))
    }) || (false)
    {
        std::process::abort();
    }
    ({
        std___cpp2rust_visitor_void__1_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
    return;
}
pub fn visit_96(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({
        std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
            (variants).clone(),
        ))
    }) || (false)
    {
        std::process::abort();
    }
    ({
        std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
    return;
}
pub fn visit_97(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    variants: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({
        std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
            (variants).clone(),
        ))
    }) || (false)
    {
        std::process::abort();
    }
    ({
        std___cpp2rust_visitor_void__1_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
    return;
}
pub fn visit_98(
    f: RvalueRef<FnPtr<Generic>>,
    variants_1: LvalueRef<std_variant_Circle__Sq_>,
    variants_2: LvalueRef<std_variant_Circle__Sq_>,
) -> i32 {
    let f = f.as_pointer();
    let variants_1 = variants_1.as_pointer();
    let variants_2 = variants_2.as_pointer();
    if ({ std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind((variants_1).clone())) })
        || (({
            std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind((variants_2).clone()))
        }) || (false))
    {
        std::process::abort();
    }
    return ({
        std___cpp2rust_visitor_int__2_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants_1 ).clone() ) , LvalueRef ::bind ( (variants_2 ).clone() ) , )
    });
}
pub fn __cpp2rust_variant_equal_99(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_equal_100(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_87(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } == {
        (({ get_87(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_equal_100(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (1_u64 as usize))
        {
            return ({
                __cpp2rust_variant_equal_101(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return (&(*({ get_86(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref()))
        == (&(*({ get_86(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref()));
}
pub fn __cpp2rust_variant_equal_101(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return ({
        (({ get_88(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } == {
        (({ get_88(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_less_102(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_less_103(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_87(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } < {
        (({ get_87(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_less_103(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (1_u64 as usize))
        {
            return ({
                __cpp2rust_variant_less_104(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return (*({ get_86(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref())
    .compare_chars(
        (*({ get_86(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref())
        .chars(),
    )
    .is_lt();
}
pub fn __cpp2rust_variant_less_104(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return ({
        (({ get_88(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } < {
        (({ get_88(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn operator_eq_105(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({
        ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone())) })
    } != {
        ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((b).clone())) })
    }) {
        return false;
    }
    return ({
        std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    }) || ({
        __cpp2rust_variant_equal_99(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_106(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({
        ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone())) })
    } != {
        ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((b).clone())) })
    }) {
        return ({
            ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (a).clone(),
                ))
            })
            .wrapping_add(1_usize)
        } < {
            ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (b).clone(),
                ))
            })
            .wrapping_add(1_usize)
        });
    }
    return (!({
        std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    })) && ({
        __cpp2rust_variant_less_102(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn swap_107(
    a: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    b: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std_variant_int__std_basic_string_char___double_::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: FnPtr<fn(i32)>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_2: FnPtr<fn(f64)>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: FnPtr<fn(i32)>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: FnPtr<fn(LvalueRef<Vec<i8>>)>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_2: FnPtr<fn(f64)>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Circle {
    #[offset(0)]
    pub r: f64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Sq {
    #[offset(0)]
    pub s: f64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Area {}
impl Area {
    pub fn operator_call_1(this: LvalueRef<Const<Self>>, c: LvalueRef<Const<Circle>>) -> f64 {
        let this = this.const_cast();
        let c = c.const_cast();
        return ((3_f64 * c.with(|__s| __s.r)) * c.with(|__s| __s.r));
    }
    pub fn operator_call_2(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Sq>>) -> f64 {
        let this = this.const_cast();
        let s = s.const_cast();
        return (s.with(|__s| __s.s) * s.with(|__s| __s.s));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        v,
        std_variant_int__std_basic_string_char___double_::constructor_1_1()
    );
    printf!(
        b"%zu %d\n",
        ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        }),
        (({ get_89(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .read())
    );
    std_variant_int__std_basic_string_char___double_ :: operator_assign_12_const_char__ref_arr6arr_0_1_0 ( LvalueRef::bind(v .as_pointer() ) , Ptr::<i8 >::from_string_literal(b"hello" ) , ) ;
    printf!(
        b"%zu %s\n",
        ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        }),
        (({ get_81(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .decay())
    );
    {
        temporary!(__tmp_3: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3 = Rc::new(RefCell::new(2.5_f64)));
            std_variant_int__std_basic_string_char___double_::operator_assign_12_double_0_2_0(
                LvalueRef::bind(v.as_pointer()),
                RvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    };
    printf!(
        b"%d %g\n",
        (({ holds_alternative_80(LvalueRef::bind(v.as_pointer()),) }) as i32),
        (({ get_90(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .read())
    );
    {
        let mut p: Ptr<i32> = ({ get_if_93((v.as_pointer())) });
        if !(p).is_null() {
            printf!(b"no%d\n", (p.read()));
        } else {
            printf!(b"null\n");
        }
    }
    object!(
        w,
        std_variant_int__std_basic_string_char___double_::constructor_2(LvalueRef::bind(
            v.as_pointer()
        ))
    );
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4 = Rc::new(RefCell::new(7)));
            std_variant_int__std_basic_string_char___double_::operator_assign_12_int_0_0_0(
                LvalueRef::bind(w.as_pointer()),
                RvalueRef::bind(__tmp_4.as_pointer()),
            )
        })
    };
    printf!(
        b"%zu %zu %d %d\n",
        ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        }),
        ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(w.as_pointer()))
        }),
        (({
            operator_eq_105(
                LvalueRef::bind(v.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_106(
                LvalueRef::bind(w.as_pointer()),
                LvalueRef::bind(v.as_pointer()),
            )
        }) as i32)
    );
    object!(mut s, (CxxVector<std_variant_Circle__Sq_>), |s| {
        CxxVector::construct((s), ())
    });
    {
        temporary!(__tmp_6: Value<Circle > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std_variant_Circle__Sq_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut s),
            (temporary!(
                __tmp_5,
                std_variant_Circle__Sq_::constructor_4_1(
                    __tmp_5.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_6 = Rc::new(RefCell::new(Circle { r: 1_f64 }))
                    ))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_8: Value<Sq > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_variant_Circle__Sq_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut s),
            (temporary!(
                __tmp_7,
                std_variant_Circle__Sq_::constructor_4_2(
                    __tmp_7.as_pointer(),
                    RvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(Sq { s: 3_f64 }))))
                )
            ))
            .bind_rvalue(),
        )
    };
    let mut t: f64 = 0_f64;
    {
        let __begin1: Value<RandomAccessIterator<std_variant_Circle__Sq_>> =
            Rc::new(RefCell::new((s).begin()));
        let __end1: Value<RandomAccessIterator<std_variant_Circle__Sq_>> =
            Rc::new(RefCell::new((s).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_variant_Circle__Sq_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_9: Value<Area > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                t += ({
                    temporary!(__tmp_9 = Rc::new(RefCell::new(<Area>::default())));
                    visit_94(
                        RvalueRef::bind(__tmp_9.as_pointer()),
                        LvalueRef::bind((x).clone()),
                    )
                })
            };
        }
    }
    printf!(b"%g\n", t);
    {
        temporary!(__tmp_10: Value<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_10 = Rc::new(RefCell::new(ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut i : i32 , | { { printf!( b"int %d\n" , i ) ;
} } ) , __base_1 : FnPtr::<fn(LvalueRef<Const<Vec<i8> >>,)>::new ( | s: LvalueRef<Const<Vec<i8> >>, | { { let s = s.const_cast(); printf!( b"str %s\n" , (s .decay()) ) ;
} } ) , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut d : f64 , | { { printf!( b"dbl %g\n" , d ) ;
} } ) , } )));
            visit_95(
                RvalueRef::bind(__tmp_10.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_11: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_11 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<i32>| {
                        let x = x.as_pointer();
                        x.write(((x.read()) + (x.read())));
                    },
                    |x: LvalueRef<f64>| {
                        let x = x.as_pointer();
                        x.write(((x.read()) + (x.read())));
                    },
                    |x: LvalueRef<Vec<i8>>| {
                        let x = x.as_pointer();
                        {
                            temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                x.write(
                                    (temporary!(
                                        __tmp_12 = Rc::new(RefCell::new({
                                            let mut __s = ({ (*x.upgrade().deref()).clone() });
                                            __s.append_chars((*x.upgrade().deref()).chars());
                                            __s
                                        }))
                                    ))
                                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                );
                            }
                        };
                    }
                )))
            );
            visit_96(
                RvalueRef::bind(__tmp_11.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        })
    };
    printf!(
        b"%d\n",
        (({ get_83(LvalueRef::bind(w.as_pointer()),) })
            .as_pointer()
            .read())
    );
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_13 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_14 = Rc::new(RefCell::new(('x' as i8))));
            std_variant_int__std_basic_string_char___double_::emplace_15_class_std_basic_string_char__int_char_0 ( LvalueRef::bind(w .as_pointer() ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_15: Value<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_15 = Rc::new(RefCell::new(ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut _a0 : i32 , | { { printf!( b"i\n" ) ;
} } ) , __base_1 : FnPtr::<fn(LvalueRef<Vec<i8> >,)>::new ( | s: LvalueRef<Vec<i8> >, | { { let s = s.as_pointer(); {let __s = (Ptr::<i8 >::from_string_literal(b"!" ) ).to_c_bytes(); s.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} ;
printf!( b"%s\n" , (s .decay()) ) ;
} } ) , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut _a0 : f64 , | { { } } ) , } )));
            visit_97(
                RvalueRef::bind(__tmp_15.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        })
    };
    let mut k: i32 = {
        temporary!(__tmp_16: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_16 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if ({ 8usize } == { 8usize }) { 1 } else { 2 };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if ({ 8usize } == { 8usize }) { 1 } else { 2 };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if ({ 8usize } == { 8usize }) { 1 } else { 2 };
                    },
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if ({ 8usize } == { 8usize }) { 1 } else { 2 };
                    }
                )))
            );
            visit_98(
                RvalueRef::bind(__tmp_16.as_pointer()),
                LvalueRef::bind((s).element((0_usize))),
                LvalueRef::bind((s).element((1_usize))),
            )
        })
    };
    printf!(b"%d\n", k);
    object!(m, std_variant_std_monostate__int_::constructor_1_1());
    printf!(
        b"%zu\n",
        ({ std_variant_std_monostate__int_::index(LvalueRef::bind(m.as_pointer()),) })
    );
    {
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_17 = Rc::new(RefCell::new(4)));
            std_variant_std_monostate__int_::operator_assign_12_int_0_1_0(
                LvalueRef::bind(m.as_pointer()),
                RvalueRef::bind(__tmp_17.as_pointer()),
            )
        })
    };
    ({
        swap_107(
            LvalueRef::bind(v.as_pointer()),
            LvalueRef::bind(w.as_pointer()),
        )
    });
    printf!(
        b"%zu %zu\n",
        ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        }),
        ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(w.as_pointer()))
        })
    );
    object!(
        z,
        std_variant_int__std_basic_string_char___double_::constructor_3(RvalueRef::bind(
            v.as_pointer()
        ))
    );
    printf!(
        b"%s\n",
        (({ get_91(LvalueRef::bind(z.as_pointer()),) })
            .as_pointer()
            .decay())
    );
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_Circle__Sq_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_variant_Circle__Sq_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_variant_Circle__Sq_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_Circle__Sq_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_Circle__Sq_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_Circle__Sq_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__std_basic_string_char___double_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_basic_string_char___double_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_variant_int__std_basic_string_char___double_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_basic_string_char___double_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_variant_std_monostate__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_std_monostate__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_std_monostate__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_std_monostate__int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = variant_npos_15.with(|_| ());
    let _ = __copies_18.with(|_| ());
    let _ = __moves_21.with(|_| ());
    let _ = __copy_assigns_24.with(|_| ());
    let _ = __move_assigns_27.with(|_| ());
    let _ = __copies_31.with(|_| ());
    let _ = __moves_35.with(|_| ());
    let _ = __copy_assigns_39.with(|_| ());
    let _ = __move_assigns_43.with(|_| ());
    let _ = __copies_53.with(|_| ());
    let _ = __moves_55.with(|_| ());
    let _ = __copy_assigns_57.with(|_| ());
    let _ = __move_assigns_59.with(|_| ());
    let _ = variant_size_v_62.with(|_| ());
    let _ = variant_size_v_64.with(|_| ());
    let _ = __cpp2rust_count_66.with(|_| ());
    let _ = __cpp2rust_count_70.with(|_| ());
}
