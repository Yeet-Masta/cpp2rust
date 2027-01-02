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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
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
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
pub fn __cpp2rust_construct_3(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_4((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_5(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_6((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Vec<i8>>) -> u64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_0 = Rc::new(RefCell::new((*args.upgrade().deref()).clone())));
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(ParameterObject<Vec<i8>>) -> usize>(0)
                    .call(ParameterObject::bind(__tmp_0.as_pointer()))
            }
        } as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    f: RvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Vec<i8>>,
) -> std_optional_unsigned_long_ {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Vec<i8>>) -> std_optional_unsigned_long_>(0)
                .call(LvalueRef::bind((args).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: RvalueRef<u64>) -> u64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(u64) -> u64>(0)
                .call(args.read())
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl std_unexpected_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, error: RvalueRef<i32>) {
        let error = error.as_pointer();
        field!(this, error_).write(error.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_unexpected_int_ {
    #[offset(0)]
    error_: i32,
}
impl std_unexpected_int_ {
    pub fn error_11(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_pointer();
        return RvalueRef::bind(field_ptr!(this, error_));
    }
}
impl std_unexpected_const_char_ptr_ {
    pub fn constructor_3_1(this: Ptr<Self>, error: Ptr<i8>) {
        field!(this, error_).write((error).clone());
    }
}
impl std_unexpected_const_char_ptr_ {
    pub fn constructor_3_2(this: Ptr<Self>, error: Ptr<i8>) {
        field!(this, error_).write((error).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_unexpected_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    error_: Ptr<i8>,
}
impl std_unexpected_const_char_ptr_ {
    pub fn error_11(this: RvalueRef<Self>) -> RvalueRef<Ptr<i8>> {
        let this = this.as_pointer();
        return RvalueRef::bind(field_ptr!(this, error_));
    }
}
impl std_expected_int__int_ {
    pub fn constructor_7_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_expected_storage_int__int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_expected_int__int_ {
    pub fn constructor_9_2(this: Ptr<Self>, other: RvalueRef<std_unexpected_int_>) {
        let other = other.as_pointer();
        std_cpp2rust_expected_storage_int__int__true_::constructor_4_2(
            field_ptr!(this, __base),
            unexpect_10.with(|rc| *rc.borrow()),
            RvalueRef::bind(
                ({ std_unexpected_int_::error_11(RvalueRef::bind((other).clone())) }).as_pointer(),
            ),
        );
    }
}
thread_local!(
    static trivial__12: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copies__14: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__16: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__18: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__21: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_expected_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_expected_storage_int__int__true_,
}
impl std_expected_int__int_ {
    pub fn operator_deref_27(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_11::value_(field_ptr!(field_ptr!(this, __base), anon_11))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn value_33(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        if !({ std_expected_int__int_::has_value(LvalueRef::bind(this.clone())) }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        anon_11::error_(field_ptr!(field_ptr!(this, __base), anon_11)).read(),
                    );
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            (anon_11::value_(field_ptr!(field_ptr!(this, __base), anon_11))).clone(),
        );
    }
    pub fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_11::error_(field_ptr!(field_ptr!(this, __base), anon_11))).clone(),
        );
    }
    pub fn error_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_11::error_(field_ptr!(field_ptr!(this, __base), anon_11))).clone(),
        );
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut state: std_cpp2rust_expected_state = field!(field!(this, __base), state_).read();
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_none);
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
        } else {
        }
    }
    pub fn operator_assign_21_int(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_int_>,
    ) -> LvalueRef<std_expected_int__int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_expected_int__int_::assign_error_65_int(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind(
                    ({ std_unexpected_int_::error_11(RvalueRef::bind((other).clone())) })
                        .as_pointer(),
                ),
            )
        };
        return LvalueRef::bind((this).clone());
    }
    fn construct_error_62_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_3(
                LvalueRef::bind(
                    (anon_11::error_(field_ptr!(field_ptr!(this, __base), anon_11))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn assign_error_65_int(this: LvalueRef<Self>, error: RvalueRef<i32>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !({ std_expected_int__int_::has_value(LvalueRef::bind(this.clone())) }) {
            anon_11::error_(field_ptr!(field_ptr!(this, __base), anon_11)).write(error.read());
        } else {
            {
                std_expected_int__int_::clear(LvalueRef::bind(this.clone()))
            };
            {
                std_expected_int__int_::construct_error_62_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((error).clone()),
                )
            };
        }
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_9_1(this: Ptr<Self>, other: RvalueRef<std_unexpected_const_char_ptr_>) {
        let other = other.as_pointer();
        std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_1(field_ptr!(this, __base), unexpect_10 .with(|rc| *rc.borrow()) , RvalueRef::bind((  { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() )) ;
    }
}
thread_local!(
    static trivial__25: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static copies__27: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__29: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__31: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__34: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) && ({
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        }) {
            swap(
                ((anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23))).clone())
                    .bind_lvalue(),
                ((anon_23::value_(field_ptr!(field_ptr!(other, __base), anon_23))).clone())
                    .bind_lvalue(),
            );
        } else if (!({
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        })) && (!({
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        })) {
            swap(
                ((anon_23::error_(field_ptr!(field_ptr!(this, __base), anon_23))).clone())
                    .bind_lvalue(),
                ((anon_23::error_(field_ptr!(field_ptr!(other, __base), anon_23))).clone())
                    .bind_lvalue(),
            );
        } else if !({
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind((other ).clone()) , LvalueRef ::bind ( (this ).clone() ) , )
            };
        } else {
            let error: Value<Vec<i8>> = Rc::new(RefCell::new(
                anon_23::error_(field_ptr!(field_ptr!(other, __base), anon_23))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            ));
            let _dtor_error = DestroyGuard::new(&error);
            {
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind((other ).clone()) , )
            };
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_int ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( (anon_23::value_(field_ptr!(field_ptr!(this , __base) , anon_23) ) ).clone() ) , )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
            };
            {
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
            };
        }
    }
    pub fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_38(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_23::error_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
        );
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut state: std_cpp2rust_expected_state = field!(field!(this, __base), state_).read();
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_none);
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
        } else {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_23::error_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
            ));
        }
    }
    pub fn operator_assign_19_int(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_21_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn value_or_41_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let other = other.as_pointer();
        if {
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            return anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23)).read();
        }
        return (other.read()) as i32;
    }
    pub fn transform_error_48_class__lambda_at_optional_variant_expected_constexpr_cpp_51_28_(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> std_expected_int__unsigned_long_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if {
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            return {
                let __v: Value<std_expected_int__unsigned_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_expected_int__unsigned_long_::constructor_10_1(
                    __v.as_pointer(),
                    in_place_0.with(|rc| *rc.borrow()),
                    LvalueRef::bind(
                        (anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
                    ),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_expected_int__unsigned_long_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_expected_int__unsigned_long_::constructor_15_2(
                __v.as_pointer(),
                <std_cpp2rust_invoke_error_t>::default(),
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(
                    (anon_23::error_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
                ),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn construct_value_61_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_3(
                LvalueRef::bind(
                    (anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_5(
                LvalueRef::bind(
                    (anon_23::error_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn assign_value_64_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if {
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23)).write(value.read());
        } else {
            {
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
            };
            {
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
            };
        }
    }
    fn assign_error_65_const_char_ptr(this: LvalueRef<Self>, error: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !({
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                let mut __tmp_1 = { error.read() };
                let __s = (__tmp_1).to_c_bytes();
                anon_23::error_(field_ptr!(field_ptr!(this, __base), anon_23))
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
        } else {
            {
                let object: Value<Vec<i8>> = Rc::new(RefCell::new({
                    let mut __bytes = (error.read()).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }));
                let _dtor_object = DestroyGuard::new(&object);
                {
                    std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
                };
                {
                    std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
}
impl std_expected_int__unsigned_long_ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_int__unsigned_long__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl std_expected_int__unsigned_long_ {
    pub fn constructor_15_2(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<Generic>>,
        error: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        std_cpp2rust_expected_storage_int__unsigned_long__true_::constructor_5_2(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((error).clone()),
        );
    }
}
thread_local!(
    static trivial__37: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copies__39: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__41: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__43: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__46: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_expected_int__unsigned_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_expected_storage_int__unsigned_long__true_,
}
impl std_expected_int__unsigned_long_ {
    pub fn error_40(this: RvalueRef<Self>) -> RvalueRef<u64> {
        let this = this.as_pointer();
        return RvalueRef::bind(
            (anon_36::error_(field_ptr!(field_ptr!(this, __base), anon_36))).clone(),
        );
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_expected_access_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_expected_access_void_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_void_>(c"St19bad_expected_accessIvE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_expected_access_void_>(
                    offset_of_field!(std_bad_expected_access_void_, __base),
                ),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_expected_access_void_>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_expected_access_void_ {
    fn delete_virtual(__p: Ptr<std_bad_expected_access_void_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    fn destroy_virtual(this: LvalueRef<std_bad_expected_access_void_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_expected_access_void_>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_expected_access_void_>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(
            b"bad access to std::expected without expected value",
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_bad_expected_access_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_expected_access_void_,
    #[offset(8)]
    error_: i32,
}
impl std_bad_expected_access_int_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_int_>(c"St19bad_expected_accessIiE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                    std_bad_expected_access_int_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                    std_bad_expected_access_int_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                    std_bad_expected_access_int_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_expected_access_void_>(
                    offset_of_field!(std_bad_expected_access_void_, __base),
                ),
            ))
        },
    };
}
impl std_bad_expected_access_int_ {
    fn delete_virtual(__p: Ptr<std_bad_expected_access_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    fn destroy_virtual(this: LvalueRef<std_bad_expected_access_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut error: i32) {
        std_bad_expected_access_void_::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        field!(this, error_).write(error);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_expected_access_int_>>) {
        let _a0 = _a0.const_cast();
        std_bad_expected_access_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        field!(this, error_).write(field!(_a0, error_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_bad_expected_access_int_>) {
        let _a0 = _a0.as_pointer();
        std_bad_expected_access_void_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        field!(this, error_).write({ (*_a0.upgrade().deref()).error_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unexpect_t {}
thread_local!(
    pub static unexpect_10: Value<std_unexpect_t> =
        Rc::new(RefCell::new(<std_unexpect_t>::default()));
);
impl std_unexpected_int_ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_const_char_ptr_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_expected_unusable_true_ {}
impl std_cpp2rust_expected_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_expected_unusable_false_ {}
impl std_cpp2rust_expected_unusable_false_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_value_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_error_t {}
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_13: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_26: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_38: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_int__int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_11).write({
            let __u: Value<anon_11> =
                Rc::new(RefCell::new(<anon_11 as ZeroInitialization>::zero_init()));
            anon_11::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_int__int__true_ {
    pub fn constructor_4_2(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_11).write({
            let __u: Value<anon_11> =
                Rc::new(RefCell::new(<anon_11 as ZeroInitialization>::zero_init()));
            anon_11::error_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_11 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_11 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_expected_storage_int__int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_11: anon_11,
    #[offset(4)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__int__true_ {}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_4_1(this: Ptr<Self>, mut _a0: std_unexpect_t , args: RvalueRef<Ptr< i8 > >, ) { let args = args.as_pointer(); field!(this, anon_23).write({ let __u: Value<anon_23> = Rc::new(RefCell::new(<anon_23 as ZeroInitialization>::zero_init())); anon_23::error_(__u.as_pointer()).write( {let mut __bytes = ( args.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_23 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub error_: Vec<i8>,
}
impl anon_23 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, error_)
    }
}
impl Default for anon_23 {
    fn default() -> Self {
        <anon_23 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_23: anon_23,
    #[offset(32)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_value as i32 )   { ;
} else if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_error as i32 )   { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_23::error_(field_ptr!(this , anon_23) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_23)));
} }
impl std_cpp2rust_expected_storage_int__unsigned_long__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_36).write({
            let __u: Value<anon_36> =
                Rc::new(RefCell::new(<anon_36 as ZeroInitialization>::zero_init()));
            anon_36::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_int__unsigned_long__true_ {
    pub fn constructor_5_2(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<Generic>>,
        error: LvalueRef<Vec<i8>>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        field!(this, anon_36).write({
            let __u: Value<anon_36> =
                Rc::new(RefCell::new(<anon_36 as ZeroInitialization>::zero_init()));
            anon_36::error_(__u.as_pointer()).write({
                __invoke_7(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((error).clone()),
                )
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_36 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_36 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_expected_storage_int__unsigned_long__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_36: anon_36,
    #[offset(8)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__unsigned_long__true_ {}
impl std_expected_int__int_ {}
impl std_expected_int__int_ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__unsigned_long_ {}
impl std_expected_int__unsigned_long_ {}
pub fn swap_63(
    a: LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__65: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_64::value_(field_ptr!(field_ptr!(this, __base), anon_64))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_30(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        {
            std_optional_int_::check(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            (anon_64::value_(field_ptr!(field_ptr!(this, __base), anon_64))).clone(),
        );
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !(field!(field!(this, __base), has_value_).read()) {
            std::process::abort();
        }
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_1(this: Ptr<Self>, value: Ptr<i8>) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , (value ).clone() ) ;
    }
}
thread_local!(
    static trivial__68: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn and_then_36_class__lambda_at_optional_variant_expected_constexpr_cpp_56_23_(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> std_optional_unsigned_long_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        const _: () = assert!(
            true,
            "cpp2rust_is_optional<__remove_cvref_t<Result>>::value"
        );;
        if field!(field!(this, __base), has_value_).read() {
            return {
                __invoke_8(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind(
                        (anon_67::value_(field_ptr!(field_ptr!(this, __base), anon_67))).clone(),
                    ),
                )
            };
        }
        return {
            let __v: Value<std_optional_unsigned_long_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_unsigned_long_::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_optional_unsigned_long_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<u64>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_optional_unsigned_long_ {
    pub fn constructor_6_2(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_optional_unsigned_long_ {
    fn constructor_11_3(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<Generic>>,
        value: RvalueRef<u64>,
    ) {
        let f = f.as_pointer();
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_3_3(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__71: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_optional_unsigned_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_unsigned_long__true_,
}
impl std_optional_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<u64> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_70::value_(field_ptr!(field_ptr!(this, __base), anon_70))).clone(),
        );
    }
    pub fn transform_41_class__lambda_at_optional_variant_expected_constexpr_cpp_57_27_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> std_optional_unsigned_long_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return {
                let __v: Value<std_optional_unsigned_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_optional_unsigned_long_::constructor_11_3(
                    __v.as_pointer(),
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind(
                        (anon_70::value_(field_ptr!(field_ptr!(this, __base), anon_70))).clone(),
                    ),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_optional_unsigned_long_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_unsigned_long_::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn or_else_45_class__lambda_at_optional_variant_expected_constexpr_cpp_58_25_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn() -> std_optional_unsigned_long_>>,
    ) -> std_optional_unsigned_long_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return (*this.upgrade().deref()).clone();
        }
        return { ({ (*f.upgrade().deref()).clone() }).call() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_66: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_69: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_72: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_64).write({
            let __u: Value<anon_64> =
                Rc::new(RefCell::new(<anon_64 as ZeroInitialization>::zero_init()));
            anon_64::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_64 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_64 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_64: anon_64,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_64).write({
            let __u: Value<anon_64> =
                Rc::new(RefCell::new(<anon_64 as ZeroInitialization>::zero_init()));
            anon_64::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t , args: Ptr< i8 > , ) { field!(this, anon_67).write({ let __u: Value<anon_67> = Rc::new(RefCell::new(<anon_67 as ZeroInitialization>::zero_init())); anon_67::value_(__u.as_pointer()).write( {let mut __bytes = (args ).to_c_bytes(); __bytes.push(0); __bytes} ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, has_value_).write(true ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_67 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: Vec<i8>,
}
impl anon_67 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_67 {
    fn default() -> Self {
        <anon_67 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_67: anon_67,
    #[offset(32)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if field!(this , has_value_).read() { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_67::value_(field_ptr!(this , anon_67) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_67)));
} }
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<u64>) {
        let args = args.as_pointer();
        field!(this, anon_70).write({
            let __u: Value<anon_70> =
                Rc::new(RefCell::new(<anon_70 as ZeroInitialization>::zero_init()));
            anon_70::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_70).write({
            let __u: Value<anon_70> =
                Rc::new(RefCell::new(<anon_70 as ZeroInitialization>::zero_init()));
            anon_70::value_(__u.as_pointer()).write((args.read()) as u64);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub fn constructor_3_3(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<Generic>>,
        value: RvalueRef<u64>,
    ) {
        let f = f.as_pointer();
        let value = value.as_pointer();
        field!(this, anon_70).write({
            let __u: Value<anon_70> =
                Rc::new(RefCell::new(<anon_70 as ZeroInitialization>::zero_init()));
            anon_70::value_(__u.as_pointer()).write({
                __invoke_9(
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_70 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_70 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_unsigned_long__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_70: anon_70,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_70).write({
            let __u: Value<anon_70> =
                Rc::new(RefCell::new(<anon_70 as ZeroInitialization>::zero_init()));
            anon_70::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_optional_int_ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_unsigned_long_ {}
impl std_optional_unsigned_long_ {}
impl std_optional_unsigned_long_ {}
thread_local!(
    pub static disable_sized_range_73: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static variant_npos_74: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__double_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__double_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_2.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static __trivial_75: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_78: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_80: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_82: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_84: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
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
pub fn __cpp2rust_index_among_86() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_87() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_87() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_77: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_76: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_true__int__double_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__int__double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__double_::construct_1(
            std___cpp2rust_union_true__int__double_::rest(this.clone()),
            in_place_index_1.with(|rc| *rc.borrow()),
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
pub fn __cpp2rust_alternative_93(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_94(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__double_::rest(all.clone())).clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_94(
    all: LvalueRef<Const<std___cpp2rust_union_true__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__double_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__double_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__double_::construct_1(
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
pub fn get_95(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    if ({ std_variant_int__double_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_93(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_96(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    return LvalueRef::bind(({ get_95(LvalueRef::bind((v).clone())) }).const_cast());
}
pub fn constant_optional_97() {
    object!(o, std_optional_int_, |o| {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_int_::constructor_6_1(
            o.clone(),
            RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(3)))),
        )
    });
    const _: () = assert!(true, "*o == 3 && o.has_value()");;
    object!(n, std_optional_int_::constructor_1());
    const _: () = assert!(true, "!n");;
    printf!(
        b"%d\n",
        ({ std_optional_int_::value_30(LvalueRef::bind(o.as_pointer()),) })
            .const_cast()
            .read()
    );
}
pub fn constant_variant_98() {
    object!(v, std_variant_int__double_, |v| {
        temporary!(__tmp_3: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__double_::constructor_4_1(
            v.clone(),
            RvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(2.5_f64)))),
        )
    });
    const _: () = assert!(true, "std::get<1>(v) == 2.5 && v.index() == 1");;
    printf!(
        b"%g\n",
        ({ get_96(LvalueRef::bind(v.as_pointer()),) })
            .const_cast()
            .read()
    );
}
pub fn constant_expected_99() {
    object!(e, std_expected_int__int_, |e| {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_int__int_::constructor_7_1(
            e.clone(),
            RvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(5)))),
        )
    });
    const _: () = assert!(true, "e.value() == 5");;
    object!(u, std_expected_int__int_, |u| {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std_unexpected_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_int__int_::constructor_9_2(
            u.clone(),
            RvalueRef::bind(temporary!(
                __tmp_5,
                std_unexpected_int_::constructor_3_1(
                    __tmp_5.as_pointer(),
                    RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(2))))
                )
            )),
        )
    });
    const _: () = assert!(true, "u.error() == 2");;
    printf!(
        b"%d\n",
        ({ std_expected_int__int_::operator_deref_27(LvalueRef::bind(e.as_pointer()),) })
            .const_cast()
            .read()
    );
}
pub fn assigned_expected_100() {
    object!(
        e,
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |e| {
            temporary!(__tmp_7: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(e.clone(), RvalueRef::bind(temporary!(__tmp_7, std_unexpected_const_char_ptr_::constructor_3_1(__tmp_7.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) ) ) ))
        }
    );
    printf!( b"%d %s\n" ,   ( { std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(e .as_pointer() ) , ) } ) as i32   ,  (  { std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(e .as_pointer() ) , ) }   ).as_pointer() .decay()  );
    {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new(5)));
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_int ( LvalueRef::bind(e .as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , )
        }
    };
    printf!( b"%d\n" ,  (  { std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(e .as_pointer() ) , ) }   ).as_pointer().read()  );
    {
        temporary!(__tmp_9: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_9,
                std_unexpected_const_char_ptr_::constructor_3_2(
                    __tmp_9.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"yy")
                )
            );
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_21_const_char_ptr ( LvalueRef::bind(e .as_pointer() ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            temporary!(__tmp_10 = Rc::new(RefCell::new(7)));
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::value_or_41_int ( LvalueRef::bind(e .as_pointer() ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , )
        })
    };
    let mut t: i32 = {
        FnPtr::<fn() -> i32 >::new ( | | -> i32 { { object!(e,  std_expected_int__int_  , |e| { temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_expected_int__int_::constructor_7_1(e.clone(), RvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(1 ))) ))  }); ;
;
{ temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<std_unexpected_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_12, std_unexpected_int_::constructor_3_1(__tmp_12.as_pointer(), RvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(3 ))) )) ); std_expected_int__int_ :: operator_assign_21_int ( LvalueRef::bind(e .as_pointer() ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   } ;
return  (  { std_expected_int__int_::error_38 ( LvalueRef::bind(e .as_pointer() ) , ) }   ).as_pointer().read()  ;
} } ) .call ( )
    };
    const _: () = assert!(true, "t == 3");;
    printf!(b"%d\n", t);
    {
        swap_63(
            LvalueRef::bind(e.as_pointer()),
            LvalueRef::bind(e.as_pointer()),
        )
    };
    {
        temporary!(__tmp_15: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<std_expected_int__unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" ,   (   ((  { std_expected_int__unsigned_long_::error_40 ( RvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(  { let __object = e .as_pointer() ; temporary!(__tmp_15 = Rc::new(RefCell::new(lambda! ( Generic , { } , | s : ParameterObject<Vec<i8> > , | -> usize { let s = s.as_pointer(); return  ( *s.upgrade().deref()  ).len() - 1  ;
} ) ))); std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::transform_error_48_class__lambda_at_optional_variant_expected_constexpr_cpp_51_28_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) }   )))) , ) }   ).as_pointer().read()) == 2_u64   ) as i32   )
    };
}
pub fn monadic_optional_101() {
    object!(o, std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(Ptr::<i8 >::from_string_literal(b"ab" ) ));
    let r: Value<std_optional_unsigned_long_> = Rc::new(RefCell::new({
        temporary!(__tmp_18: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_optional_unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<std_optional_unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<FnPtr<fn() -> std_optional_unsigned_long_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = temporary!(
                __tmp_16 = Rc::new(RefCell::new({
                    let __object = temporary!(
                        __tmp_17 = Rc::new(RefCell::new({
                            let __object = o.as_pointer();
                            temporary!(
                                __tmp_18 = Rc::new(RefCell::new(lambda!(
                                    Generic,
                                    {},
                                    |s: LvalueRef<Vec<i8>>| -> std_optional_unsigned_long_ {
                                        let s = s.as_pointer();
                                        return {
                                            temporary!(__tmp_19: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                let __v: Value<std_optional_unsigned_long_> =
                                                    Rc::new(RefCell::new(
                                                        ZeroInitialization::zero_init(),
                                                    ));
                                                std_optional_unsigned_long_::constructor_6_1(
                                                    __v.as_pointer(),
                                                    RvalueRef::bind(temporary!(
                                                        __tmp_19 = Rc::new(RefCell::new(
                                                            ((*s.upgrade().deref()).len() - 1)
                                                                as u64
                                                        ))
                                                    )),
                                                );
                                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                            }
                                        };
                                    }
                                )))
                            );
                            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::and_then_36_class__lambda_at_optional_variant_expected_constexpr_cpp_56_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_18.as_pointer() ) , )
                        }))
                    );
                    temporary!(
                        __tmp_20 =
                            Rc::new(RefCell::new(lambda!(Generic, {}, |mut n: u64| -> u64 {
                                return (n).wrapping_mul(2_u64);
                            })))
                    );
                    std_optional_unsigned_long_::transform_41_class__lambda_at_optional_variant_expected_constexpr_cpp_57_27_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , )
                }))
            );
            temporary!(
                __tmp_21 = Rc::new(RefCell::new(
                    FnPtr::<fn() -> std_optional_unsigned_long_>::new(
                        || -> std_optional_unsigned_long_ {
                            {
                                return {
                                    temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        let __v: Value<std_optional_unsigned_long_> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        std_optional_unsigned_long_::constructor_6_2(
                                            __v.as_pointer(),
                                            RvalueRef::bind(temporary!(
                                                __tmp_22 = Rc::new(RefCell::new(1))
                                            )),
                                        );
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                };
                            }
                        }
                    )
                ))
            );
            std_optional_unsigned_long_::or_else_45_class__lambda_at_optional_variant_expected_constexpr_cpp_58_25_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_21.as_pointer() ) , )
        }
    }));
    printf!(
        b"%zu\n",
        ({ std_optional_unsigned_long_::operator_deref_25(LvalueRef::bind(r.as_pointer()),) })
            .as_pointer()
            .read()
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        constant_optional_97()
    };
    {
        constant_variant_98()
    };
    {
        constant_expected_99()
    };
    {
        assigned_expected_100()
    };
    {
        monadic_optional_101()
    };
    0
}
pub fn raw_address_102(object: LvalueRef<i32>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_103(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_4(mut location: Ptr<i32>, args: RvalueRef<i32>) -> Ptr<i32> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_102(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<i32>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_6(mut location: Ptr<Vec<i8>>, args: RvalueRef<Vec<i8>>) -> Ptr<Vec<i8>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_103(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl CopyAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = trivial__12.with(|_| ());
    let _ = copies__14.with(|_| ());
    let _ = moves__16.with(|_| ());
    let _ = copy_assigns__18.with(|_| ());
    let _ = move_assigns__21.with(|_| ());
    let _ = trivial__25.with(|_| ());
    let _ = copies__27.with(|_| ());
    let _ = moves__29.with(|_| ());
    let _ = copy_assigns__31.with(|_| ());
    let _ = move_assigns__34.with(|_| ());
    let _ = trivial__37.with(|_| ());
    let _ = copies__39.with(|_| ());
    let _ = moves__41.with(|_| ());
    let _ = copy_assigns__43.with(|_| ());
    let _ = move_assigns__46.with(|_| ());
    let _ = unexpect_10.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_13.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_26.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_38.with(|_| ());
    let _ = trivial__65.with(|_| ());
    let _ = trivial__68.with(|_| ());
    let _ = trivial__71.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_66.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_69.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_72.with(|_| ());
    let _ = disable_sized_range_73.with(|_| ());
    let _ = variant_npos_74.with(|_| ());
    let _ = __trivial_75.with(|_| ());
    let _ = __copies_78.with(|_| ());
    let _ = __moves_80.with(|_| ());
    let _ = __copy_assigns_82.with(|_| ());
    let _ = __move_assigns_84.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_77.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_76.with(|_| ());
}
