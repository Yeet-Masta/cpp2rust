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
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
pub fn __cpp2rust_construct_1(object: LvalueRef<T>, args: RvalueRef<T>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<T>();
        T::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_2(object: LvalueRef<T>, args: LvalueRef<Const<T>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<T>();
        T::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_3(object: LvalueRef<T>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<T>();
        T::constructor_1(__p.clone(), args.read());
        __p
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
thread_local!(
    pub static nullopt_4: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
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
    static trivial__6: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_assign_11(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_int_> {
        let this = this.as_pointer();
        {
            std_optional_int_::reset(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
        }
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_5::value_(field_ptr!(field_ptr!(this, __base), anon_5))).clone(),
        );
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_5::value_(field_ptr!(field_ptr!(this, __base), anon_5))).clone(),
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
    pub fn value_or_34_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let other = other.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return anon_5::value_(field_ptr!(field_ptr!(this, __base), anon_5)).read();
        }
        return (other.read()) as i32;
    }
}
impl std_optional_std_basic_string_char__ {
    pub fn constructor_6_1(this: Ptr<Self>, value: Ptr<i8>) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            (value).clone(),
        );
    }
}
thread_local!(
    static trivial__10: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_optional_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_cpp2rust_optional_storage_std_basic_string_char___false_,
}
impl std_optional_std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(field_ptr!(
            this, __base
        ));
    }
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return (anon_8::value_(field_ptr!(field_ptr!(this, __base), anon_8))).clone();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_or_35_const_char__ref_arr5arr(
        this: RvalueRef<Self>,
        __return: Ptr<Vec<i8>>,
        other: Ptr<i8>,
    ) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            __return.write(
                anon_8::value_(field_ptr!(field_ptr!(this, __base), anon_8))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
            return;
        }
        __return.write({
            let mut __bytes = (other).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
}
thread_local!(
    static trivial__13: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_optional_T_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_T__false_,
}
impl std_optional_T_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_T__false_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std_optional_T_>>) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage_T__false_::constructor_1(field_ptr!(this, __base));
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_T_::construct_36_const_struct_T_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        (anon_12::value_(field_ptr!(field_ptr!(other, __base), anon_12))).clone(),
                    ),
                )
            };
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
            {
                <T as Destructible>::destroy(LvalueRef::bind(
                    (anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12))).clone(),
                ))
            };
        }
    }
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<T> {
        let this = this.as_pointer();
        return (anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12))).clone();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_31(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = this.as_pointer();
        {
            std_optional_T_::check(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            (anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12))).clone(),
        );
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !(field!(field!(this, __base), has_value_).read()) {
            std::process::abort();
        }
    }
    pub fn operator_assign_15_struct_T_0(
        this: LvalueRef<Self>,
        value: RvalueRef<T>,
    ) -> LvalueRef<std_optional_T_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            assign!(*anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12)) = value);
        } else {
            {
                std_optional_T_::construct_36_struct_T(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_18_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            std_optional_T_::reset(LvalueRef::bind(this.clone()))
        };
        {
            std_optional_T_::construct_36_int(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((args).clone()),
            )
        };
        return LvalueRef::bind(
            (anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12))).clone(),
        );
    }
    fn construct_36_struct_T(this: LvalueRef<Self>, args: RvalueRef<T>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_1(
                LvalueRef::bind(
                    (anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36_const_struct_T_ref(this: LvalueRef<Self>, args: LvalueRef<Const<T>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_2(
                LvalueRef::bind(
                    (anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_3(
                LvalueRef::bind(
                    (anon_12::value_(field_ptr!(field_ptr!(this, __base), anon_12))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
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
    pub static cpp2rust_is_trivial_optional_7: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_11: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_14: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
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
        field!(this, anon_5).write({
            let __u: Value<anon_5> =
                Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init()));
            anon_5::value_(__u.as_pointer()).write(args.read());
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
pub struct anon_5 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_5 {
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
    pub anon_5: anon_5,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_5).write({
            let __u: Value<anon_5> =
                Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init()));
            anon_5::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: Ptr<i8>) {
        field!(this, anon_8).write({
            let __u: Value<anon_8> =
                Rc::new(RefCell::new(<anon_8 as ZeroInitialization>::zero_init()));
            anon_8::value_(__u.as_pointer()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_8 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: Vec<i8>,
}
impl anon_8 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_8 {
    fn default() -> Self {
        <anon_8 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(32)]
    pub anon_8: anon_8,
    #[offset(32)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_8).write({
            let __u: Value<anon_8> =
                Rc::new(RefCell::new(<anon_8 as ZeroInitialization>::zero_init()));
            anon_8::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_8::value_(field_ptr!(this, anon_8))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_8)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(4)]
pub struct anon_12 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub value_: T,
}
impl anon_12 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<T> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_12 {
    fn default() -> Self {
        <anon_12 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_T__false_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_12: anon_12,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_T__false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_12).write({
            let __u: Value<anon_12> =
                Rc::new(RefCell::new(<anon_12 as ZeroInitialization>::zero_init()));
            anon_12::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_T__false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            {
                <T as Destructible>::destroy(LvalueRef::bind(
                    (anon_12::value_(field_ptr!(this, anon_12))).clone(),
                ))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_12)));
    }
}
impl std_optional_int_ {}
impl std_optional_std_basic_string_char__ {}
pub fn operator_eq_30(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }) as i32 } == {
        ({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) }) as i32
    }) && ((!({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }))
        || ({
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()
        } == {
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()
        }));
}
pub fn operator_eq_31(a: LvalueRef<Const<std_optional_int_>>, mut _a1: std_nullopt_t) -> bool {
    let a = a.const_cast();
    return !({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) });
}
pub fn operator_eq_32(a: LvalueRef<Const<std_optional_int_>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) })
        && ({
            ({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()
        } == { b.read() });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        printf!(b"c%d ", v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        printf!(b"cc%d ", field!(this, v).read());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(0);
        printf!(b"m%d ", field!(this, v).read());
    }
}
impl CopyAssignable for T {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        printf!(b"a%d ", field!(this, v).read());
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"d%d ", field!(this, v).read());
    }
}
pub fn f_33(mut x: i32) -> std_optional_int_ {
    if x > 0 {
        return {
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_optional_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_optional_int_::constructor_6_1(
                    __v.as_pointer(),
                    RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(x * 2)))),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return {
        let __v: Value<std_optional_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_optional_int_::constructor_2(__v.as_pointer(), nullopt_4.with(|rc| *rc.borrow()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn g_34(__return: Ptr<std_optional_std_basic_string_char__>, mut b: bool) {
    if !(b) {
        std_optional_std_basic_string_char__::constructor_1(__return.clone());
        return;
    }
    std_optional_std_basic_string_char__::constructor_6_1(
        __return.clone(),
        Ptr::<i8>::from_string_literal(b"hello"),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<std_optional_int_> = Rc::new(RefCell::new({ f_33(3) }));
    let b: Value<std_optional_int_> = Rc::new(RefCell::new({ f_33(-1_i32) }));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            ({ std_optional_int_::has_value(LvalueRef::bind(a.as_pointer()),) }) as i32,
            ({ std_optional_int_::operator_deref_25(LvalueRef::bind(a.as_pointer()),) })
                .as_pointer()
                .read(),
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new(-7_i32)));
                std_optional_int_::value_or_34_int(
                    LvalueRef::bind(b.as_pointer()),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                )
            }
        )
    };
    {
        object!(s, std_optional_std_basic_string_char__, |s| ({
            g_34(s.clone(), true)
        }));
        if { std_optional_std_basic_string_char__::to_bool(LvalueRef::bind(s.as_pointer())) } {
            printf!(
                b"%s %zu\n",
                ({
                    std_optional_std_basic_string_char__::operator_arrow_23(LvalueRef::bind(
                        s.as_pointer(),
                    ))
                })
                .decay(),
                (*({
                    std_optional_std_basic_string_char__::operator_arrow_23(LvalueRef::bind(
                        s.as_pointer(),
                    ))
                })
                .upgrade()
                .deref())
                .len()
                    - 1
            );
        }
    }
    {
        temporary!(__tmp_3: Value<std_optional_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s\n",
            temporary!(__tmp_2, {
                std_optional_std_basic_string_char__::value_or_35_const_char__ref_arr5arr(
                    RvalueRef::bind(temporary!(__tmp_3, { g_34(__tmp_3.as_pointer(), false,) })),
                    __tmp_2.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"none"),
                )
            })
            .decay()
        )
    };
    {
        object!(o, std_optional_T_::constructor_1());
        {
            temporary!(__tmp_4: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_4, T::constructor_1(__tmp_4.as_pointer(), 4));
                std_optional_T_::operator_assign_15_struct_T_0(
                    LvalueRef::bind(o.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            }
        };
        object!(
            p,
            std_optional_T_::constructor_4(LvalueRef::bind(o.as_pointer()))
        );
        {
            std_optional_T_::reset(LvalueRef::bind(o.as_pointer()))
        };
        field!(
            { std_optional_T_::operator_arrow_23(LvalueRef::bind(p.as_pointer()),) },
            v
        )
        .write(9);
        printf!(
            b"%d %d\n",
            ({ std_optional_T_::has_value(LvalueRef::bind(o.as_pointer()),) }) as i32,
            field!(
                ({ std_optional_T_::value_31(LvalueRef::bind(p.as_pointer()),) }).as_pointer(),
                v
            )
            .read()
        );
        {
            temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new(7)));
                std_optional_T_::emplace_18_int(
                    LvalueRef::bind(o.as_pointer()),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                )
            }
        };
    }
    printf!(b"\n");
    object!(mut v, CxxVector<std_optional_int_>, |v| {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Box<[ std_optional_int_ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            v,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_6, {
                    std_optional_int_::constructor_6_1(
                        __tmp_6.as_pointer().decay().offset(0),
                        RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(1)))),
                    );
                    std_optional_int_::constructor_2(
                        __tmp_6.as_pointer().decay().offset(1),
                        nullopt_4.with(|rc| *rc.borrow()),
                    );
                    std_optional_int_::constructor_6_1(
                        __tmp_6.as_pointer().decay().offset(2),
                        RvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(3)))),
                    );
                })
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let mut n: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<std_optional_int_>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<std_optional_int_>> =
            Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_optional_int_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            if { std_optional_int_::to_bool(LvalueRef::bind((x).clone())) } {
                n += ({ std_optional_int_::operator_deref_25(LvalueRef::bind((x).clone())) })
                    .as_pointer()
                    .read();
            }
        }
    }
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            n,
            ({
                temporary!(__tmp_9 = Rc::new(RefCell::new(6)));
                operator_eq_32(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            }) as i32,
            ({
                operator_eq_31(
                    LvalueRef::bind(b.as_pointer()),
                    nullopt_4.with(|rc| *rc.borrow()),
                )
            }) as i32
        )
    };
    std_optional_int_::operator_assign_11(
        LvalueRef::bind(a.as_pointer()),
        nullopt_4.with(|rc| *rc.borrow()),
    );
    printf!(
        b"%d\n",
        ({
            operator_eq_30(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32
    );
    return 0;
}
pub fn allocator_allocate_35(
    self_: LvalueRef<CxxAllocator<std_optional_int_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_optional_int_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_optional_int_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_36(_a0: LvalueRef<Const<CxxAllocator<std_optional_int_>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_37(
    _a0: LvalueRef<CxxAllocator<std_optional_int_>>,
    mut object: Ptr<std_optional_int_>,
    args: LvalueRef<Const<std_optional_int_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_optional_int_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_38(
    _a0: LvalueRef<CxxAllocator<std_optional_int_>>,
    mut object: Ptr<std_optional_int_>,
    args: RvalueRef<std_optional_int_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_optional_int_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_39(
    _a0: LvalueRef<CxxAllocator<std_optional_int_>>,
    mut object: Ptr<std_optional_int_>,
) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_optional_T_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_T_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_T_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_T_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_std_basic_string_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = nullopt_4.with(|_| ());
    let _ = trivial__6.with(|_| ());
    let _ = trivial__10.with(|_| ());
    let _ = trivial__13.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_7.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_11.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_14.with(|_| ());
}
