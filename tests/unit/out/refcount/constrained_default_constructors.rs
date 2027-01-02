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
pub fn __cpp2rust_construct_1(
    object: LvalueRef<FnPtr<fn(i32) -> usize>>,
    args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_2((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_3(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_4((object).clone(), LvalueRef::bind((args).clone()))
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
impl std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<FnPtr<fn(i32) -> usize>>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
    }
}
thread_local!(
    static trivial__7: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_ , }
impl std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub fn constructor_4(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_optional__lambda_at_constrained_default_constructors_cpp_39_12__>,
        >,
    ) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_::constructor_1(field_ptr!(this, __base)) ;
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::construct_36_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_5::value_(field_ptr!(field_ptr!(other , __base) , anon_5) ) ).clone() ) , )
            };
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_5::value_(field_ptr!(field_ptr!(this, __base), anon_5))).clone(),
            ));
        }
    }
    pub fn operator_deref_24(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> usize>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_5::value_(field_ptr!(field_ptr!(this, __base), anon_5))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn emplace_18_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
    ) -> LvalueRef<FnPtr<fn(i32) -> usize>> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::reset(
                LvalueRef::bind(this.clone()),
            )
        };
        {
            std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::construct_36_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , )
        };
        return LvalueRef::bind(
            (anon_5::value_(field_ptr!(field_ptr!(this, __base), anon_5))).clone(),
        );
    }
    fn construct_36_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_1(
                LvalueRef::bind(
                    (anon_5::value_(field_ptr!(field_ptr!(this, __base), anon_5))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
thread_local!(
    static trivial__10: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
        }
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_9::value_(field_ptr!(field_ptr!(this, __base), anon_9))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn emplace_18_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            std_optional_int_::reset(LvalueRef::bind(this.clone()))
        };
        {
            std_optional_int_::construct_36_const_int_ref(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((args).clone()),
            )
        };
        return LvalueRef::bind(
            (anon_9::value_(field_ptr!(field_ptr!(this, __base), anon_9))).clone(),
        );
    }
    fn construct_36_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_3(
                LvalueRef::bind(
                    (anon_9::value_(field_ptr!(field_ptr!(this, __base), anon_9))).clone(),
                ),
                LvalueRef::bind((args).clone()),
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
    pub static cpp2rust_is_trivial_optional_8: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_11: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: RvalueRef<FnPtr<fn(i32) -> usize>>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_5).write({
            let __u: Value<anon_5> =
                Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init()));
            anon_5::value_(__u.as_pointer()).write((*args.upgrade().deref()).move_from());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_5 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: FnPtr<fn(i32) -> usize>,
}
impl anon_5 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<FnPtr<fn(i32) -> usize>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_5 {
    fn default() -> Self {
        <anon_5 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_5: anon_5,
    #[offset(32)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_ {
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
impl Destructible
    for std_cpp2rust_optional_storage__lambda_at_constrained_default_constructors_cpp_39_12___false_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_5::value_(field_ptr!(this, anon_5))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_5)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_9 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_9 {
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
    pub anon_9: anon_9,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {}
impl std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, MoveAssignable)]
#[byte_size(40)]
pub struct Box__lambda_at_constrained_default_constructors_cpp_39_12__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_optional__lambda_at_constrained_default_constructors_cpp_39_12__,
}
impl Box__lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<Box__lambda_at_constrained_default_constructors_cpp_39_12__>>,
    ) {
        let _a0 = _a0.const_cast();
        std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_11_1(this: Ptr<Self>, __a0: RvalueRef<FnPtr<fn(i32) -> usize>>) {
        let __a0 = __a0.as_pointer();
        std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_6_1(
            field_ptr!(this, __base),
            RvalueRef::bind((__a0).clone()),
        );
    }
}
impl CopyAssignable for Box__lambda_at_constrained_default_constructors_cpp_39_12__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Box__lambda_at_constrained_default_constructors_cpp_39_12__>>,
    ) -> LvalueRef<Box__lambda_at_constrained_default_constructors_cpp_39_12__> {
        let this = this.as_pointer();
        let o = o.const_cast();
        if this != (o) {
            if {
                std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::to_bool(
                    LvalueRef::bind(field_ptr!(o, __base)),
                )
            } {
                {
                    std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::emplace_18_const_class__lambda_at_constrained_default_constructors_cpp_39_12__ref ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (  { std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ :: operator_deref_24 ( LvalueRef::bind(field_ptr!(o , __base) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_optional__lambda_at_constrained_default_constructors_cpp_39_12__::reset(
                        LvalueRef::bind(field_ptr!(this, __base)),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(8)]
pub struct Box_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_optional_int_,
}
impl Box_int_ {}
impl CopyAssignable for Box_int_ {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Box_int_>>) -> LvalueRef<Box_int_> {
        let this = this.as_pointer();
        let o = o.const_cast();
        if this != (o) {
            if { std_optional_int_::to_bool(LvalueRef::bind(field_ptr!(o, __base))) } {
                {
                    std_optional_int_::emplace_18_const_int_ref(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        LvalueRef::bind(
                            ({
                                std_optional_int_::operator_deref_24(LvalueRef::bind(field_ptr!(
                                    o, __base
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            } else {
                {
                    std_optional_int_::reset(LvalueRef::bind(field_ptr!(this, __base)))
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct View_int___lambda_at_constrained_default_constructors_cpp_39_12__ {
    #[offset(0)]
    pub b: i32,
    #[offset(8)]
    #[byte_size(40)]
    pub f: Box__lambda_at_constrained_default_constructors_cpp_39_12__,
}
impl View_int___lambda_at_constrained_default_constructors_cpp_39_12__ {
    pub fn constructor_2(this: Ptr<Self>, mut b: i32, f: FnPtr<fn(i32) -> usize>) {
        let f: Value<FnPtr<fn(i32) -> usize>> = Rc::new(RefCell::new(f));
        field!(this, b).write(b);
        Box__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_11_1(
            field_ptr!(this, f),
            RvalueRef::bind(f.as_pointer()),
        );
    }
    pub fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> usize {
        let this = this.const_cast();
        return {
            ({ (   *(  { std_optional__lambda_at_constrained_default_constructors_cpp_39_12__ :: operator_deref_24 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f) , __base) ) , ) }   ).const_cast().upgrade().deref()    ).clone() }) .call (   field!(this , b).read() + i   , )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<View_int___lambda_at_constrained_default_constructors_cpp_39_12__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, b).write(field!(_a0, b).read());
        Box__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_2(
            field_ptr!(this, f),
            LvalueRef::bind(field_ptr!(_a0, f)),
        );
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<View_int___lambda_at_constrained_default_constructors_cpp_39_12__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
        Box__lambda_at_constrained_default_constructors_cpp_39_12__::constructor_2(
            field_ptr!(this, f),
            LvalueRef::bind(field_ptr!(_a0, f)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_ {
    #[offset(0)]
    #[byte_size(48)]
    pub b: View_int___lambda_at_constrained_default_constructors_cpp_39_12__,
    #[offset(48)]
    #[byte_size(8)]
    pub f: Box_int_,
}
impl View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_ {
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_4(
            field_ptr!(this, b),
            LvalueRef::bind(field_ptr!(_a0, b)),
        );
        field!(this, f).write(field!(_a0, f).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_5(
            field_ptr!(this, b),
            RvalueRef::bind(field_ptr!(_a0, b)),
        );
        field!(this, f).write({ (*_a0.upgrade().deref()).f.clone() });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let f: Value<FnPtr<fn(i32) -> usize>> = Rc::new(RefCell::new(lambda!(
        {
            let s: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
        },
        |mut i: i32| -> usize {
            return ((*s.borrow()).len() - 1).wrapping_add(i as usize);
        }
    )));
    let _dtor_f = DestroyGuard::new(&f);
    object!(
        v,
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_2(3, {
            (*f.borrow()).copy_from()
        })
    );
    object!(
        w,
        View_int___lambda_at_constrained_default_constructors_cpp_39_12__::constructor_4(
            LvalueRef::bind(v.as_pointer())
        )
    );
    assign!(w = v);
    printf!(
        b"%zu %zu\n",
        {
            View_int___lambda_at_constrained_default_constructors_cpp_39_12__::at(
                LvalueRef::bind(v.as_pointer()),
                4,
            )
        },
        {
            View_int___lambda_at_constrained_default_constructors_cpp_39_12__::at(
                LvalueRef::bind(w.as_pointer()),
                5,
            )
        }
    );
    let mut p: Ptr<View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_> =
        Ptr::<View_View_int___lambda_at_constrained_default_constructors_cpp_39_12____int_>::null();
    0
}
pub fn raw_address_22(object: LvalueRef<FnPtr<fn(i32) -> usize>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_23(object: LvalueRef<i32>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_2(
    mut location: Ptr<FnPtr<fn(i32) -> usize>>,
    args: LvalueRef<Const<FnPtr<fn(i32) -> usize>>>,
) -> Ptr<FnPtr<fn(i32) -> usize>> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_22(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<FnPtr<fn(i32) -> usize>>();
            (__p.clone()).write({ (*args.upgrade().deref()).copy_from() });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_4(mut location: Ptr<i32>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
    let args = args.const_cast();
    {
        return {
            let __p =
                ({ raw_address_23(LvalueRef::bind((location).clone())) }).reinterpret_cast::<i32>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = trivial__7.with(|_| ());
    let _ = trivial__10.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_8.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_11.with(|_| ());
}
