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
pub fn __invoke_2(f: RvalueRef<Area>, args: LvalueRef<Circle>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            Area::operator_call_1(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(f: RvalueRef<Area>, args: LvalueRef<Sq>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            Area::operator_call_2(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ ((*f.upgrade().deref()).__base).clone() }).call(args.read())
        };
        return;
    }
}
pub fn __invoke_5(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<f64>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ ((*f.upgrade().deref()).__base_2).clone() }).call(args.read())
        };
        return;
    }
}
pub fn __invoke_6(
    f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
    args: LvalueRef<Vec<i8>>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ ((*f.upgrade().deref()).__base_1).clone() }).call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<i32>)>(0)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_8(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<f64>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<f64>)>(1)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Vec<i8>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Vec<i8>>)>(2)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_10(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ ((*f.upgrade().deref()).__base).clone() }).call(args.read())
        };
        return;
    }
}
pub fn __invoke_11(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<f64>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ ((*f.upgrade().deref()).__base_2).clone() }).call(args.read())
        };
        return;
    }
}
pub fn __invoke_12(
    f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
    args: LvalueRef<Vec<i8>>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ ((*f.upgrade().deref()).__base_1).clone() }).call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_13(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Circle>>) -> i32>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_14(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Sq>>) -> i32>(1)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Sq>,
    args_2: LvalueRef<Circle>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Sq>>, LvalueRef<Const<Circle>>) -> i32>(2)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_16(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Circle>,
    args_2: LvalueRef<Sq>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Circle>>, LvalueRef<Const<Sq>>) -> i32>(3)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_construct_17(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn __cpp2rust_construct_18(object: LvalueRef<f64>, args: RvalueRef<f64>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_19(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_20(object: LvalueRef<Vec<i8>>, args: LvalueRef<Const<Vec<i8>>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn __cpp2rust_construct_21(object: LvalueRef<f64>, args: LvalueRef<Const<f64>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_22(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
thread_local!(
    pub static variant_npos_23: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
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
        std___cpp2rust_variant_storage_true__Circle__Sq_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_variant_Circle__Sq_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<Sq>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__Circle__Sq_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static __trivial_24: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_27: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_30: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_33: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_36: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_Circle__Sq_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_variant_storage_true__Circle__Sq_,
}
impl std_variant_Circle__Sq_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if { std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind(this.clone())) }
        {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
}
impl std_variant_int__std_basic_string_char___double_ {
    pub fn construct(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
        );
    }
}
thread_local!(
    static __trivial_40: Value<bool> = Rc::new(RefCell::new((true) && ((false) && (true))));
);
thread_local!(
    static __copies_44: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __moves_48: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __copy_assigns_52: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __move_assigns_56: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_variant_int__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_,
}
impl std_variant_int__std_basic_string_char___double_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let other = other.const_cast();
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::constructor_1(
            field_ptr!(this, __base),
        );
        {
            std_variant_int__std_basic_string_char___double_::__copy_20_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let other = other.as_pointer();
        std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::constructor_1(
            field_ptr!(this, __base),
        );
        {
            std_variant_int__std_basic_string_char___double_::__move_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int__std_basic_string_char___double_::valueless_by_exception(
                LvalueRef::bind(this.clone()),
            )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_int__std_basic_string_char___double_::__swap_25_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            object!(
                moved,
                std_variant_int__std_basic_string_char___double_::constructor_3(RvalueRef::bind(
                    (other).clone()
                ))
            );
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                    LvalueRef::bind(field_ptr!(other, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char___double_::__move_21_0(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            };
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char___double_::__move_21_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(moved.as_pointer()),
                )
            };
        }
    }
    pub fn operator_assign_11_const_char__ref_arr6arr_0_1_0(
        this: LvalueRef<Self>,
        value: Ptr<i8>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
            match (
                { (value).clone() },
                ({
                    __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer(),
            ) {
                (mut __tmp_0, __tmp_1) => {
                    let __s = (__tmp_0).to_c_bytes();
                    __tmp_1.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                }
            };
        } else {
            {
                temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new({
                            let mut __bytes = (value).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std_variant_int__std_basic_string_char___double_::emplace_12_1_class_std_basic_string_char__0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , )
                }
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_double_0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
            let __rhs = value.read();
            ({
                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_int__std_basic_string_char___double_::emplace_12_2_double_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_int_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char___double_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
            let __rhs = value.read();
            ({
                __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_int__std_basic_string_char___double_::emplace_12_0_int_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char___double_::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_2_double_0(this: LvalueRef<Self>, args: RvalueRef<f64>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char___double_::__construct_19_2_double(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_0_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char___double_::__construct_19_0_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        {
            let value: Value<Vec<i8>> = Rc::new(RefCell::new(
                vec![args_1.read(); ((args_0.read()) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            ));
            let _dtor_value = DestroyGuard::new(&value);
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char___double_::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_14_class_std_basic_string_char__int_char_0(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return LvalueRef::bind(
            ({
                std_variant_int__std_basic_string_char___double_::emplace_12_1_int_char_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args_0).clone()),
                    RvalueRef::bind((args_1).clone()),
                )
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_17(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_double(this: LvalueRef<Self>, args: RvalueRef<f64>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_18(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_19(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_20(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_const_double_ref(this: LvalueRef<Self>, args: LvalueRef<Const<f64>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_21(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_22(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_int__std_basic_string_char___double_::__construct_19_0_const_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__copy_20_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_int__std_basic_string_char___double_::__construct_19_1_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_64 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__copy_20_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 2_u64 {
                {
                    std_variant_int__std_basic_string_char___double_::__construct_19_2_const_double_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_65 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__copy_20_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_int__std_basic_string_char___double_::__construct_19_0_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(
                            ({
                                __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__move_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_int__std_basic_string_char___double_::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_60 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__move_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 2_u64 {
                {
                    std_variant_int__std_basic_string_char___double_::__construct_19_2_double(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(
                            ({
                                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__move_21_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __swap_25_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__swap_25_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__swap_25_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__std_basic_string_char___double_::__swap_25_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl std_variant_std_monostate__int_ {
    pub fn construct_1(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_true__std_monostate__int_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
        );
    }
}
thread_local!(
    static __trivial_66: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_68: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_70: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_72: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_74: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_variant_std_monostate__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_variant_storage_true__std_monostate__int_,
}
impl std_variant_std_monostate__int_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_std_monostate__int_::valueless_by_exception(LvalueRef::bind(this.clone()))
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn operator_assign_11_int_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_std_monostate__int_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
            let __rhs = value.read();
            ({
                __cpp2rust_alternative_76(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_std_monostate__int_::emplace_12_1_int_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_1_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_true__std_monostate__int_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_std_monostate__int_::__construct_19_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_76(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_22(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_76(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
}
thread_local!(
    pub static variant_size_v_77: Value<usize> = Rc::new(RefCell::new((3 as u64) as usize));
);
thread_local!(
    pub static variant_size_v_79: Value<usize> = Rc::new(RefCell::new((2 as u64) as usize));
);
thread_local!(
    pub static __cpp2rust_count_81: Value<usize> = Rc::new(RefCell::new(
        ((false as usize) as usize).wrapping_add(
            ((false as usize) as usize)
                .wrapping_add(((true as usize) as usize).wrapping_add(0_usize) as usize)
                as usize,
        ),
    ));
);
pub fn __cpp2rust_index_among_85() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_86() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_87() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_87() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_88() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_88() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_89() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_90() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_90() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __cpp2rust_moves_into_variant_91: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_93: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_95: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_is_made_first_96: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (32usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_100: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<f64>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_104: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<i32>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_108: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<i32>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_43: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_42: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_41: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_26: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_25: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_67: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({ let __u: Value<std___cpp2rust_union_false__int__std_basic_string_char___double_> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__std_basic_string_char___double_ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__std_basic_string_char___double_::first(__u.as_pointer()).write( 0_i32 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub rest: std___cpp2rust_union_false__std_basic_string_char___double_,
}
impl std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__std_basic_string_char___double_> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({ let __u: Value<std___cpp2rust_union_false__int__std_basic_string_char___double_> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__std_basic_string_char___double_ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__std_basic_string_char___double_::none(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl Destructible for std___cpp2rust_union_false__int__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub first: Vec<i8>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__double_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__double_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[derive(Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__double_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false__double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__double_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
impl std___cpp2rust_union_true__Circle__Sq_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<Circle>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__Circle__Sq_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__Circle__Sq_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__Circle__Sq_::first(__u.as_pointer())
                .write(*args.upgrade().deref());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_true__Circle__Sq_ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<Sq>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__Circle__Sq_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__Sq_::construct_1(
            std___cpp2rust_union_true__Circle__Sq_::rest(this.clone()),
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
pub struct std___cpp2rust_union_true__Circle__Sq_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__Circle__Sq_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Circle> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__Sq_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__Circle__Sq_ {}
impl std___cpp2rust_union_true__Sq_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<Sq>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__Sq_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__Sq_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__Sq_::first(__u.as_pointer()).write(*args.upgrade().deref());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__Sq_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__Sq_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Sq> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__Sq_ {}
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
impl std___cpp2rust_union_true__std_monostate__int_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({
            let __u: Value<std___cpp2rust_union_true__std_monostate__int_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__std_monostate__int_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__std_monostate__int_::first(__u.as_pointer())
                .write(<std_monostate>::default());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct std___cpp2rust_union_true__std_monostate__int_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__std_monostate__int_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_monostate> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__int_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__std_monostate__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct std___cpp2rust_union_true__int_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__int_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__int_ {}
pub fn __cpp2rust_alternative_62(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_60(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_139(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_139(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_61(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_140(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_140(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_141(LvalueRef::bind(
                    (std___cpp2rust_union_false__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_141(
    all: LvalueRef<std___cpp2rust_union_false__double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_false__double_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_65(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_142(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_142(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_143(LvalueRef::bind(
                    (std___cpp2rust_union_false__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_143(
    all: LvalueRef<Const<std___cpp2rust_union_false__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind((std___cpp2rust_union_false__double_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_64(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_144(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_144(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_63(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_145(
    all: LvalueRef<std___cpp2rust_union_true__Circle__Sq_>,
) -> LvalueRef<Sq> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_146(LvalueRef::bind(
                    (std___cpp2rust_union_true__Circle__Sq_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_146(all: LvalueRef<std___cpp2rust_union_true__Sq_>) -> LvalueRef<Sq> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__Sq_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_147(
    all: LvalueRef<std___cpp2rust_union_true__Circle__Sq_>,
) -> LvalueRef<Circle> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__Circle__Sq_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_76(
    all: LvalueRef<std___cpp2rust_union_true__std_monostate__int_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_148(LvalueRef::bind(
                    (std___cpp2rust_union_true__std_monostate__int_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_148(
    all: LvalueRef<std___cpp2rust_union_true__int_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__int_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__int__std_basic_string_char___double_::construct_1(
            field_ptr!(this, __all),
            index,
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __all: std___cpp2rust_union_false__int__std_basic_string_char___double_,
    #[offset(32)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_union_false__int__std_basic_string_char___double_::constructor_1(
            field_ptr!(this, __all),
        );
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_0 ( LvalueRef::bind(this.clone()) , )
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_1 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    ({ __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(this, __all))) })
                        .as_pointer(),
                ));
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_2 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 2_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__destroy_7_3 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_3(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char___double_::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
    }
}
impl std___cpp2rust_variant_storage_true__Circle__Sq_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<Circle>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__Circle__Sq_::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_true__Circle__Sq_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<Sq>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__Circle__Sq_::construct_2(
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
pub struct std___cpp2rust_variant_storage_true__Circle__Sq_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __all: std___cpp2rust_union_true__Circle__Sq_,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__Circle__Sq_ {}
impl std___cpp2rust_variant_storage_true__std_monostate__int_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_true__std_monostate__int_::construct_1(field_ptr!(this, __all), index);
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_variant_storage_true__std_monostate__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __all: std___cpp2rust_union_true__std_monostate__int_,
    #[offset(4)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__std_monostate__int_ {
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
}
impl std_variant_Circle__Sq_ {}
impl std_variant_Circle__Sq_ {}
impl std_variant_int__std_basic_string_char___double_ {}
impl std_variant_std_monostate__int_ {}
pub fn holds_alternative_149(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let v = v.const_cast();
    const _: () = assert!(true, "__cpp2rust_count<T, Ts...> == 1");;
    return {
        { std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) }
    } == { { __cpp2rust_index_among_86() } };
}
pub fn get_150(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    if ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_151(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let v = v.as_pointer();
    if ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_152(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<f64> {
    let v = v.as_pointer();
    if ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (2_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_153(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Circle> {
    let v = v.as_pointer();
    if ({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_147(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_154(v: LvalueRef<std_variant_Circle__Sq_>) -> LvalueRef<Sq> {
    let v = v.as_pointer();
    if ({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_155(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_156(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let v = v.const_cast();
    if ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_64(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_157(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    if ({ std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone())) })
        != (2_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_65(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_158(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_150(LvalueRef::bind((v).clone())) }).as_pointer());
}
pub fn get_159(v: LvalueRef<std_variant_int__std_basic_string_char___double_>) -> LvalueRef<f64> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_152(LvalueRef::bind((v).clone())) }).as_pointer());
}
pub fn get_160(
    v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_151(LvalueRef::bind((v).clone())) }).as_pointer());
}
pub fn get_if_161(mut v: Ptr<std_variant_int__std_basic_string_char___double_>) -> Ptr<i32> {
    return if (!((v).is_null()))
        && (({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((v).clone()))
        }) == (0_u64 as usize))
    {
        ({ __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer()
    } else {
        Ptr::<i32>::null()
    };
}
pub fn get_if_162(mut v: Ptr<std_variant_int__std_basic_string_char___double_>) -> Ptr<i32> {
    return { get_if_161(v) };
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
        return {
            std___cpp2rust_visitor_double__1_::visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
    }
    pub fn visit_from_2_0_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if ({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_double__1_::visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Circle_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(({ get_153(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        };
    }
    pub fn visit_from_2_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref(
        f: RvalueRef<Area>,
        v: LvalueRef<std_variant_Circle__Sq_>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        return {
            std___cpp2rust_visitor_double__0_::visit_1_struct_Area_struct_Sq_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(({ get_154(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_double__0_ {}
impl std___cpp2rust_visitor_double__0_ {
    pub fn visit_1_struct_Area_struct_Sq_ref(f: RvalueRef<Area>, args: LvalueRef<Sq>) -> f64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return {
                __invoke_3(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_struct_Area_struct_Circle_ref(
        f: RvalueRef<Area>,
        args: LvalueRef<Circle>,
    ) -> f64 {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return {
                __invoke_2(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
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
        {
            std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
        return;
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
        return;
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            std___cpp2rust_visitor_void__1_::visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
        return;
    }
    pub fn visit_from_2_0_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        v: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (0_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_150 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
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
            if ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (1_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_151 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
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
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_152 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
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
            if ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (0_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(({ get_150(LvalueRef::bind((v).clone())) }).as_pointer()),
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
            if ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (1_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_variant_cpp_46_14__class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_151 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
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
                LvalueRef::bind(({ get_152(LvalueRef::bind((v).clone())) }).as_pointer()),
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
            if ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (0_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_150 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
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
            if ({
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (1_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_variant_int__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_151 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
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
            std___cpp2rust_visitor_void__0_::visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_152 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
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
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_5(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_6(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_42_17___class__lambda_at_variant_cpp_43_17___class__lambda_at_variant_cpp_44_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_4(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_8(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_9(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_variant_cpp_46_14__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_7(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___double_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_11(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___class_std_basic_string_char__ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_12(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_struct_ov_class__lambda_at_variant_cpp_49_17___class__lambda_at_variant_cpp_50_17___class__lambda_at_variant_cpp_54_17___int_ref(
        f: RvalueRef<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ >,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            {
                __invoke_10(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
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
        return {
            std___cpp2rust_visitor_int__2_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        };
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
            if ({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__2_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_153 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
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
        return {
            std___cpp2rust_visitor_int__1_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_154 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__1_ {}
impl std___cpp2rust_visitor_int__1_ {
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return {
            std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        };
    }
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_Circle__Sq_>,
        rest: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return {
            std___cpp2rust_visitor_int__1_::visit_from_2_0_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        };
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
            if ({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_153 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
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
        return {
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_154 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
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
            if ({ std_variant_Circle__Sq_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__1_::visit_from_2_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Circle_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_153 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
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
        return {
            std___cpp2rust_visitor_int__0_::visit_1_class__lambda_at_variant_cpp_57_7__struct_Circle_ref_struct_Sq_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_154 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__0_ {}
impl std___cpp2rust_visitor_int__0_ {
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Sq_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Sq>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_14(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_class__lambda_at_variant_cpp_57_7__struct_Sq_ref_struct_Circle_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args_1: LvalueRef<Sq>,
        args_2: LvalueRef<Circle>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_15(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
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
            return {
                __invoke_16(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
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
            return {
                __invoke_13(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn visit_163(f: RvalueRef<Area>, variants: LvalueRef<std_variant_Circle__Sq_>) -> f64 {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({ std_variant_Circle__Sq_::valueless_by_exception(LvalueRef::bind((variants).clone())) })
        || (false)
    {
        std::process::abort();
    }
    return {
        std___cpp2rust_visitor_double__1_::visit_1_struct_Area_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    };
}
pub fn visit_164(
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
pub fn visit_165(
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
pub fn visit_166(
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
pub fn visit_167(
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
    return {
        std___cpp2rust_visitor_int__2_::visit_1_class__lambda_at_variant_cpp_57_7__class_std_variant_struct_Circle__struct_Sq__ref_class_std_variant_struct_Circle__struct_Sq__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants_1 ).clone() ) , LvalueRef ::bind ( (variants_2 ).clone() ) , )
    };
}
pub fn __cpp2rust_variant_equal_168(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (0_u64 as usize)
        {
            return {
                __cpp2rust_variant_equal_169(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            };
        }
    }
    return {
        ({ get_155(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ get_155(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    };
}
pub fn __cpp2rust_variant_equal_169(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (1_u64 as usize)
        {
            return {
                __cpp2rust_variant_equal_170(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            };
        }
    }
    return (&(*({ get_156(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref()))
        == (&(*({ get_156(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref()));
}
pub fn __cpp2rust_variant_equal_170(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return {
        ({ get_157(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ get_157(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    };
}
pub fn __cpp2rust_variant_less_171(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (0_u64 as usize)
        {
            return {
                __cpp2rust_variant_less_172(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            };
        }
    }
    return {
        ({ get_155(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } < {
        ({ get_155(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    };
}
pub fn __cpp2rust_variant_less_172(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if ({
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone()))
        }) != (1_u64 as usize)
        {
            return {
                __cpp2rust_variant_less_173(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            };
        }
    }
    return (*({ get_156(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref())
    .compare_chars(
        (*({ get_156(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref())
        .chars(),
    )
    .is_lt();
}
pub fn __cpp2rust_variant_less_173(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return {
        ({ get_157(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } < {
        ({ get_157(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    };
}
pub fn operator_eq_174(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if { { std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone())) } }
        != {
            {
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (b).clone(),
                ))
            }
        }
    {
        return false;
    }
    return ({
        std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    }) || ({
        __cpp2rust_variant_equal_168(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_175(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char___double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if { { std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind((a).clone())) } }
        != {
            {
                std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(
                    (b).clone(),
                ))
            }
        }
    {
        return {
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
        };
    }
    return (!({
        std_variant_int__std_basic_string_char___double_::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    })) && ({
        __cpp2rust_variant_less_171(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn swap_176(
    a: LvalueRef<std_variant_int__std_basic_string_char___double_>,
    b: LvalueRef<std_variant_int__std_basic_string_char___double_>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_variant_int__std_basic_string_char___double_::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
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
        return (3_f64 * field!(c, r).read()) * field!(c, r).read();
    }
    pub fn operator_call_2(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Sq>>) -> f64 {
        let this = this.const_cast();
        let s = s.const_cast();
        return field!(s, s).read() * field!(s, s).read();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, std_variant_int__std_basic_string_char___double_());
    printf!(
        b"%zu %d\n",
        {
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        },
        ({ get_158(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .read()
    );
    std_variant_int__std_basic_string_char___double_ :: operator_assign_11_const_char__ref_arr6arr_0_1_0 ( LvalueRef::bind(v .as_pointer() ) , Ptr::<i8 >::from_string_literal(b"hello" ) , ) ;
    printf!(
        b"%zu %s\n",
        {
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        },
        ({ get_151(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .decay()
    );
    {
        temporary!(__tmp_3: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_3 = Rc::new(RefCell::new(2.5_f64)));
            std_variant_int__std_basic_string_char___double_::operator_assign_11_double_0_2_0(
                LvalueRef::bind(v.as_pointer()),
                RvalueRef::bind(__tmp_3.as_pointer()),
            )
        }
    };
    printf!(
        b"%d %g\n",
        ({ holds_alternative_149(LvalueRef::bind(v.as_pointer()),) }) as i32,
        ({ get_159(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .read()
    );
    {
        let mut p: Ptr<i32> = { get_if_162(v.as_pointer()) };
        if !(p).is_null() {
            printf!(b"no%d\n", p.read());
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
        {
            temporary!(__tmp_4 = Rc::new(RefCell::new(7)));
            std_variant_int__std_basic_string_char___double_::operator_assign_11_int_0_0_0(
                LvalueRef::bind(w.as_pointer()),
                RvalueRef::bind(__tmp_4.as_pointer()),
            )
        }
    };
    printf!(
        b"%zu %zu %d %d\n",
        {
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        },
        {
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(w.as_pointer()))
        },
        ({
            operator_eq_174(
                LvalueRef::bind(v.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        }) as i32,
        ({
            operator_lt_175(
                LvalueRef::bind(w.as_pointer()),
                LvalueRef::bind(v.as_pointer()),
            )
        }) as i32
    );
    object!(mut s, CxxVector<std_variant_Circle__Sq_>, |s| {
        CxxVector::construct(s, ())
    });
    {
        temporary!(__tmp_5: Value<Circle > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(&mut s, {
            let __v: Value<std_variant_Circle__Sq_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_variant_Circle__Sq_::constructor_4_1(
                __v.as_pointer(),
                RvalueRef::bind(temporary!(
                    __tmp_5 = Rc::new(RefCell::new(Circle { r: 1_f64 }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    };
    {
        temporary!(__tmp_6: Value<Sq > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(&mut s, {
            let __v: Value<std_variant_Circle__Sq_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_variant_Circle__Sq_::constructor_4_2(
                __v.as_pointer(),
                RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(Sq { s: 3_f64 })))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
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
                temporary!(__tmp_7: Value<Area > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                t += {
                    temporary!(__tmp_7 = Rc::new(RefCell::new(<Area>::default())));
                    visit_163(
                        RvalueRef::bind(__tmp_7.as_pointer()),
                        LvalueRef::bind((x).clone()),
                    )
                }
            };
        }
    }
    printf!(b"%g\n", t);
    {
        temporary!(__tmp_8: Value<ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new(ov__lambda_at_variant_cpp_42_17____lambda_at_variant_cpp_43_17____lambda_at_variant_cpp_44_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut i : i32 , | { { printf!( b"int %d\n" , i ) ;
} } ) , __base_1 : FnPtr::<fn(LvalueRef<Const<Vec<i8> >>,)>::new ( | s: LvalueRef<Const<Vec<i8> >>, | { { let s = s.const_cast(); printf!( b"str %s\n" ,  s .decay()  ) ;
} } ) , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut d : f64 , | { { printf!( b"dbl %g\n" , d ) ;
} } ) , } )));
            visit_164(
                RvalueRef::bind(__tmp_8.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_9: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_9 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<i32>| {
                        let x = x.as_pointer();
                        x.write((x.read()) + (x.read()));
                    },
                    |x: LvalueRef<f64>| {
                        let x = x.as_pointer();
                        x.write((x.read()) + (x.read()));
                    },
                    |x: LvalueRef<Vec<i8>>| {
                        let x = x.as_pointer();
                        {
                            temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                x.write(
                                    (temporary!(
                                        __tmp_10 = Rc::new(RefCell::new({
                                            let mut __s = { (*x.upgrade().deref()).clone() };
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
            visit_165(
                RvalueRef::bind(__tmp_9.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        }
    };
    printf!(
        b"%d\n",
        ({ get_150(LvalueRef::bind(w.as_pointer()),) })
            .as_pointer()
            .read()
    );
    {
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_11 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_12 = Rc::new(RefCell::new('x' as i8)));
            std_variant_int__std_basic_string_char___double_::emplace_14_class_std_basic_string_char__int_char_0 ( LvalueRef::bind(w .as_pointer() ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_13: Value<ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_13 = Rc::new(RefCell::new(ov__lambda_at_variant_cpp_49_17____lambda_at_variant_cpp_50_17____lambda_at_variant_cpp_54_17__ { __base : FnPtr::<fn(i32 ,)>::new ( | mut _a0 : i32 , | { { printf!( b"i\n" ) ;
} } ) , __base_1 : FnPtr::<fn(LvalueRef<Vec<i8> >,)>::new ( | s: LvalueRef<Vec<i8> >, | { { let s = s.as_pointer(); {let __s = (Ptr::<i8 >::from_string_literal(b"!" ) ).to_c_bytes(); s.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} ;
printf!( b"%s\n" ,  s .decay()  ) ;
} } ) , __base_2 : FnPtr::<fn(f64 ,)>::new ( | mut _a0 : f64 , | { { } } ) , } )));
            visit_166(
                RvalueRef::bind(__tmp_13.as_pointer()),
                LvalueRef::bind(w.as_pointer()),
            )
        }
    };
    let mut k: i32 = {
        temporary!(__tmp_14: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_14 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if { 8usize } == { 8usize } { 1 } else { 2 };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if { 8usize } == { 8usize } { 1 } else { 2 };
                    },
                    |a: LvalueRef<Const<Sq>>, b: LvalueRef<Const<Circle>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if { 8usize } == { 8usize } { 1 } else { 2 };
                    },
                    |a: LvalueRef<Const<Circle>>, b: LvalueRef<Const<Sq>>| -> i32 {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return if { 8usize } == { 8usize } { 1 } else { 2 };
                    }
                )))
            );
            visit_167(
                RvalueRef::bind(__tmp_14.as_pointer()),
                LvalueRef::bind((s).element(0_usize)),
                LvalueRef::bind((s).element(1_usize)),
            )
        }
    };
    printf!(b"%d\n", k);
    object!(m, std_variant_std_monostate__int_::construct_1());
    printf!(b"%zu\n", {
        std_variant_std_monostate__int_::index(LvalueRef::bind(m.as_pointer()))
    });
    {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_15 = Rc::new(RefCell::new(4)));
            std_variant_std_monostate__int_::operator_assign_11_int_0_1_0(
                LvalueRef::bind(m.as_pointer()),
                RvalueRef::bind(__tmp_15.as_pointer()),
            )
        }
    };
    {
        swap_176(
            LvalueRef::bind(v.as_pointer()),
            LvalueRef::bind(w.as_pointer()),
        )
    };
    printf!(
        b"%zu %zu\n",
        {
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(v.as_pointer()))
        },
        {
            std_variant_int__std_basic_string_char___double_::index(LvalueRef::bind(w.as_pointer()))
        }
    );
    object!(
        z,
        std_variant_int__std_basic_string_char___double_::constructor_3(RvalueRef::bind(
            v.as_pointer()
        ))
    );
    printf!(
        b"%s\n",
        ({ get_160(LvalueRef::bind(z.as_pointer()),) })
            .as_pointer()
            .decay()
    );
    return 0;
}
pub fn allocator_allocate_177(
    self_: LvalueRef<CxxAllocator<std_variant_Circle__Sq_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_variant_Circle__Sq_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_variant_Circle__Sq_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_178(
    _a0: LvalueRef<Const<CxxAllocator<std_variant_Circle__Sq_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(16usize as u64)
        as usize;
}
pub fn allocator_construct_179(
    _a0: LvalueRef<CxxAllocator<std_variant_Circle__Sq_>>,
    mut object: Ptr<std_variant_Circle__Sq_>,
    args: RvalueRef<std_variant_Circle__Sq_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_variant_Circle__Sq_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_180(
    _a0: LvalueRef<CxxAllocator<std_variant_Circle__Sq_>>,
    mut object: Ptr<std_variant_Circle__Sq_>,
) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_Circle__Sq_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Destructible for std___cpp2rust_union_false__double_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std___cpp2rust_union_false__double_::destroy is never defined")
    }
}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_basic_string_char___double_::destroy is never defined"
        )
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = variant_npos_23.with(|_| ());
    let _ = __trivial_24.with(|_| ());
    let _ = __copies_27.with(|_| ());
    let _ = __moves_30.with(|_| ());
    let _ = __copy_assigns_33.with(|_| ());
    let _ = __move_assigns_36.with(|_| ());
    let _ = __trivial_40.with(|_| ());
    let _ = __copies_44.with(|_| ());
    let _ = __moves_48.with(|_| ());
    let _ = __copy_assigns_52.with(|_| ());
    let _ = __move_assigns_56.with(|_| ());
    let _ = __trivial_66.with(|_| ());
    let _ = __copies_68.with(|_| ());
    let _ = __moves_70.with(|_| ());
    let _ = __copy_assigns_72.with(|_| ());
    let _ = __move_assigns_74.with(|_| ());
    let _ = variant_size_v_77.with(|_| ());
    let _ = variant_size_v_79.with(|_| ());
    let _ = __cpp2rust_count_81.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_91.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_93.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_95.with(|_| ());
    let _ = __cpp2rust_is_made_first_96.with(|_| ());
    let _ = __cpp2rust_is_made_first_100.with(|_| ());
    let _ = __cpp2rust_is_made_first_104.with(|_| ());
    let _ = __cpp2rust_is_made_first_108.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_43.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_42.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_41.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_26.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_25.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_67.with(|_| ());
}
