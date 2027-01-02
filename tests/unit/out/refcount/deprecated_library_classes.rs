extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_deref_0(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>) -> i32>>>,
    object: LvalueRef<Ptr<X>>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return { (f.read()).call(LvalueRef::bind(object.read())) };
}
pub fn __invoke_1(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>) -> i32>>>,
    args: LvalueRef<Ptr<X>>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                return {
                    __cpp2rust_invoke_memfun_deref_0(
                        LvalueRef::bind((f).clone()),
                        LvalueRef::bind((args).clone()),
                    )
                };
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(
    f: LvalueRef<FnPtr<fn(i32, i64) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i64>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return { (f.read()).call(args_1.read(), args_2.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__X_ptr_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Ptr<X>>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__X_ptr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<X>,
}
impl std___cpp2rust_tuple_elements_0__X_ptr_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write(*first.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__X_ptr_>,
) -> LvalueRef<Ptr<X>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_X_ptr_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr<X>>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__X_ptr_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_X_ptr__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_X_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__X_ptr_,
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1___unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
}
pub fn get_6(t: LvalueRef<std_tuple_X_ptr_>) -> LvalueRef<Ptr<X>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_7(t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_8(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_5(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_1_ {}
thread_local!(
    pub static _1_9: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>) -> i32>>>,
        bound: RvalueRef<Ptr<X>>,
    ) {
        let f = f.as_pointer();
        let bound = bound.as_pointer();
        field!(this, __base).write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__int__X_ptr____const__void_ >::default() );
        field!(this, f_).write(f.read());
        std_tuple_X_ptr_::constructor_3_1(
            field_ptr!(this, bound_),
            RvalueRef::bind((bound).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_bind_result_std___cpp2rust_deduced__int__X_ptr____const__void_,
    #[offset(0)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>) -> i32>>,
    #[offset(16)]
    #[byte_size(8)]
    bound_: std_tuple_X_ptr_,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    pub fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__X_ptr__void__const__struct_X_ptr__0 ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0_ >::default() , )
        };
    }
    fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__X_ptr__void__const__struct_X_ptr__0(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_>,
        mut _a1: std___cpp2rust_indices_0_,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let bound: Ptr<std_tuple_X_ptr_> = field_ptr!(self_, bound_);
        {
            return {
                __invoke_1(
                    LvalueRef::bind(field_ptr!(self_, f_)),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_bound_X_ptr__void_::get_1_struct_X_ptr(LvalueRef::bind(
                                ({ get_6(LvalueRef::bind((bound).clone())) }).as_pointer(),
                            ))
                        })
                        .as_pointer(),
                    ),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: FnPtr<fn(i32 ,i64 ,) -> i32 > , bound_2: RvalueRef<i32 >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound_2 = bound_2.as_pointer(); let bound_3 = bound_3.const_cast(); field!(this, __base).write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__int__ptr__int__long___void_ >::default() ); field!(this, f_).write((f ).clone() ); std_tuple_int__std___cpp2rust_placeholder_1__::constructor_3_1(field_ptr!(this, bound_), RvalueRef::bind((bound_2 ).clone() ), LvalueRef::bind((bound_3 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_bind_result_std___cpp2rust_deduced__int__ptr__int__long___void_,
    #[offset(0)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32, i64) -> i32>,
    #[offset(8)]
    #[byte_size(4)]
    bound_: std_tuple_int__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ { pub fn operator_call_2_long ( this: LvalueRef<Self> , args: RvalueRef<i64 >, ) -> i32 { let this = this.as_pointer(); let args = args.as_pointer(); return   { std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__ptr__int__long___int__struct_std___cpp2rust_placeholder_1____0_1_long ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__ptr__int__long___int__struct_std___cpp2rust_placeholder_1____0_1_long ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0__1_ , args: RvalueRef<i64 >, ) -> i32 { let self_ = self_.as_pointer(); let args = args.as_pointer(); let bound : Ptr< std_tuple_int__std___cpp2rust_placeholder_1__ > = field_ptr!(self_ , bound_) ;
;
;
{ return   { __invoke_2 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , LvalueRef ::bind ( (  { std___cpp2rust_bound_int__void_::get_1_int_long ( LvalueRef ::bind ( (  { get_7 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (  { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__long ( LvalueRef ::bind ( (  { get_8 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) , ) }   ;
} panic!("ub: non-void function does not return a value") } }
pub fn __cpp2rust_nth_argument_10(arg: RvalueRef<i64>) -> RvalueRef<i64> {
    let arg = arg.as_pointer();
    {
        return RvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_X_ptr__result_X_ptr_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_X_ptr__result_X_ptrconst_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_X_ptr__result_X_ptrvolatile_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_X_ptr__result_X_ptrconst_volatile_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_X_ptr__void_ {}
impl std___cpp2rust_bound_X_ptr__void_ {
    pub fn get_1_struct_X_ptr(bound: LvalueRef<Ptr<X>>) -> LvalueRef<Ptr<X>> {
        let bound = bound.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_int__long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_const_int__long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_volatile_int__long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_const_volatile_int__long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__void_ {}
impl std___cpp2rust_bound_int__void_ {
    pub fn get_1_int_long(bound: LvalueRef<i32>, _a1: RvalueRef<i64>) -> LvalueRef<i32> {
        let bound = bound.as_pointer();
        let _a1 = _a1.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___long_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___long_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___long_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___long_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub fn get_1_struct_std___cpp2rust_placeholder_1__long(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i64>,
    ) -> RvalueRef<i64> {
        let _a0 = _a0.as_pointer();
        let args = args.as_pointer();
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_10(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_deduced {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__int__X_ptr____const__void_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__int__ptr__int__long___void_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ { }
pub fn bind_11(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>) -> i32>>>,
    args: RvalueRef<Ptr<X>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn bind_12 ( f : FnPtr<fn(i32 ,i64 ,) -> i32 > , args_1: RvalueRef<i32 >, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__{
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , (f ).clone() , RvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_auto_ptr_Derived_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Derived>,
}
impl std_auto_ptr_Derived_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Derived>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, mut other: std_auto_ptr_ref_Derived_) {
        field!(this, pointer_).write((other.pointer).clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Derived> {
        let this = this.as_pointer();
        let mut p: Ptr<Derived> = field!(this, pointer_).cloned();
        field!(this, pointer_).write(Ptr::<Derived>::null());
        return p;
    }
    pub fn to_std_auto_ptr_ref_Derived__14_struct_Derived(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_Derived_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_auto_ptr_ref_Derived_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_auto_ptr_ref_Derived_::constructor_1(__v.as_pointer(), {
                std_auto_ptr_Derived_::release(LvalueRef::bind(this.clone()))
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn to_std_auto_ptr_ref_Base__14_struct_Base(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_Base_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_auto_ptr_ref_Base_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_auto_ptr_ref_Base_::constructor_1(
                __v.as_pointer(),
                ({ std_auto_ptr_Derived_::release(LvalueRef::bind(this.clone())) })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Destructible for std_auto_ptr_Derived_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_auto_ptr_VDerived_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<VDerived>,
}
impl std_auto_ptr_VDerived_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<VDerived>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, mut other: std_auto_ptr_ref_VDerived_) {
        field!(this, pointer_).write((other.pointer).clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<VDerived> {
        let this = this.as_pointer();
        let mut p: Ptr<VDerived> = field!(this, pointer_).cloned();
        field!(this, pointer_).write(Ptr::<VDerived>::null());
        return p;
    }
    pub fn to_std_auto_ptr_ref_VDerived__14_struct_VDerived(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_VDerived_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_auto_ptr_ref_VDerived_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_auto_ptr_ref_VDerived_::constructor_1(__v.as_pointer(), {
                std_auto_ptr_VDerived_::release(LvalueRef::bind(this.clone()))
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn to_std_auto_ptr_ref_VBase__14_struct_VBase(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_VBase_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_auto_ptr_ref_VBase_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_auto_ptr_ref_VBase_::constructor_1(
                __v.as_pointer(),
                ({ std_auto_ptr_VDerived_::release(LvalueRef::bind(this.clone())) })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Destructible for std_auto_ptr_VDerived_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_auto_ptr_Base_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Base>,
}
impl std_auto_ptr_Base_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Base>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn operator_assign_8(
        this: LvalueRef<Self>,
        mut other: std_auto_ptr_ref_Base_,
    ) -> LvalueRef<std_auto_ptr_Base_> {
        let this = this.as_pointer();
        {
            std_auto_ptr_Base_::reset(LvalueRef::bind(this.clone()), (other.pointer).clone())
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Base> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<Base>) {
        let this = this.as_pointer();
        if { (p).clone() } != { field!(this, pointer_).cloned() } {
            {
                let __p = field!(this, pointer_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, pointer_).write((p).clone());
        }
    }
}
impl Destructible for std_auto_ptr_Base_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_auto_ptr_VBase_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<VBase>,
}
impl std_auto_ptr_VBase_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<VBase>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, mut other: std_auto_ptr_ref_VBase_) {
        field!(this, pointer_).write((other.pointer).clone());
    }
    pub fn operator_assign_8(
        this: LvalueRef<Self>,
        mut other: std_auto_ptr_ref_VBase_,
    ) -> LvalueRef<std_auto_ptr_VBase_> {
        let this = this.as_pointer();
        {
            std_auto_ptr_VBase_::reset(LvalueRef::bind(this.clone()), (other.pointer).clone())
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<VBase>) {
        let this = this.as_pointer();
        if { (p).clone() } != { field!(this, pointer_).cloned() } {
            {
                let __p = field!(this, pointer_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, pointer_).write((p).clone());
        }
    }
}
impl Destructible for std_auto_ptr_VBase_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_auto_ptr_ref_Derived_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer: Ptr<Derived>,
}
impl std_auto_ptr_ref_Derived_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Derived>) {
        field!(this, pointer).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_auto_ptr_ref_VDerived_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer: Ptr<VDerived>,
}
impl std_auto_ptr_ref_VDerived_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<VDerived>) {
        field!(this, pointer).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_auto_ptr_ref_Base_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer: Ptr<Base>,
}
impl std_auto_ptr_ref_Base_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Base>) {
        field!(this, pointer).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_auto_ptr_ref_VBase_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer: Ptr<VBase>,
}
impl std_auto_ptr_ref_VBase_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<VBase>) {
        field!(this, pointer).write((p).clone());
    }
}
pub type std_pointer_safety = i32;
pub const std_pointer_safety_relaxed: std_pointer_safety = 0;
pub const std_pointer_safety_preferred: std_pointer_safety = 1;
pub const std_pointer_safety_strict: std_pointer_safety = 2;
pub fn get_pointer_safety_13() -> std_pointer_safety {
    return std_pointer_safety_relaxed;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    pub b: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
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
    };
}
impl Base {
    fn delete_virtual(__p: Ptr<Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base {
    fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, b).write(field!(_a0, b).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, b).write(1);
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Base,
    #[offset(12)]
    pub d: i32,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Derived {
    fn delete_virtual(__p: Ptr<Derived>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Derived {
    fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, d).write(field!(_a0, d).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_pointer();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, d).write({ (*_a0.upgrade().deref()).d });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, d).write(2);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct VBase {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<VBase_VTable>,
}
pub struct VBase_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<VBase>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<VBase>),
    pub __destroy: fn(Ptr<VBase>),
}
impl VBase {
    const __VTABLE_0: VBase_VTable = VBase_VTable {
        __type: TypeInfo::of::<VBase>(c"5VBase"),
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
    };
}
impl VBase {
    fn delete_virtual(__p: Ptr<VBase>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl VBase {
    fn destroy_virtual(this: LvalueRef<VBase>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl VBase {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<VBase>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&VBase::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&VBase::__VTABLE_0));
    }
}
impl Destructible for VBase {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&VBase::__VTABLE_0));
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~VBase")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct VDerived {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: VBase,
}
impl VDerived {
    const __VTABLE_0: VBase_VTable = VBase_VTable {
        __type: TypeInfo::of::<VDerived>(c"8VDerived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<VDerived>(offset_of_field!(VDerived, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<VDerived>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<VDerived>(offset_of_field!(VDerived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<VDerived>(offset_of_field!(VDerived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl VDerived {
    fn delete_virtual(__p: Ptr<VDerived>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl VDerived {
    fn destroy_virtual(this: LvalueRef<VDerived>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl VDerived {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<VDerived>>) {
        let _a0 = _a0.const_cast();
        VBase::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&VDerived::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        VBase::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&VDerived::__VTABLE_0));
    }
}
impl Destructible for VDerived {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&VDerived::__VTABLE_0));
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~VDerived")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn make_14(__return: Ptr<std_auto_ptr_Derived_>) {
    {
        temporary!(__tmp_0: Value<std_auto_ptr_Derived_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_auto_ptr_Derived_::constructor_4(__return.clone(), {
            std_auto_ptr_Derived_::to_std_auto_ptr_ref_Derived__14_struct_Derived(LvalueRef::bind(
                temporary!(
                    __tmp_0,
                    std_auto_ptr_Derived_::constructor_1(__tmp_0.as_pointer(), {
                        let __p = Ptr::alloc(<Derived as ZeroInitialization>::zero_init());
                        Derived::constructor_1(__p.clone());
                        __p
                    })
                ),
            ))
        })
    };
    return;
}
pub fn vmake_15(__return: Ptr<std_auto_ptr_VDerived_>) {
    {
        temporary!(__tmp_1: Value<std_auto_ptr_VDerived_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_auto_ptr_VDerived_::constructor_4(__return.clone(), {
            std_auto_ptr_VDerived_::to_std_auto_ptr_ref_VDerived__14_struct_VDerived(
                LvalueRef::bind(temporary!(
                    __tmp_1,
                    std_auto_ptr_VDerived_::constructor_1(__tmp_1.as_pointer(), {
                        let __p = Ptr::alloc(<VDerived as ZeroInitialization>::zero_init());
                        VDerived::constructor_1(__p.clone());
                        __p
                    })
                )),
            )
        })
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct X {}
impl X {
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 3;
    }
    pub fn g(this: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = this.as_pointer();
        return i;
    }
}
pub fn fn_16(mut a: i32, mut b: i64) -> i32 {
    return a + (b as i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, std_auto_ptr_Base_::constructor_1(Ptr::<Base>::null()));
    {
        temporary!(__tmp_2: Value<std_auto_ptr_Derived_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_auto_ptr_Base_::operator_assign_8(LvalueRef::bind(p.as_pointer()), {
            std_auto_ptr_Derived_::to_std_auto_ptr_ref_Base__14_struct_Base(LvalueRef::bind(
                temporary!(__tmp_2, { make_14(__tmp_2.as_pointer(),) }),
            ))
        })
    };
    printf!(
        b"%d\n",
        field!(
            { std_auto_ptr_Base_::operator_arrow(LvalueRef::bind(p.as_pointer()),) },
            b
        )
        .read()
    );
    object!(q, std_auto_ptr_VBase_::constructor_1(Ptr::<VBase>::null()));
    {
        temporary!(__tmp_3: Value<std_auto_ptr_VDerived_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_auto_ptr_VBase_::operator_assign_8(LvalueRef::bind(q.as_pointer()), {
            std_auto_ptr_VDerived_::to_std_auto_ptr_ref_VBase__14_struct_VBase(LvalueRef::bind(
                temporary!(__tmp_3, { vmake_15(__tmp_3.as_pointer(),) }),
            ))
        })
    };
    object!(r, std_auto_ptr_VBase_, |r| {
        temporary!(__tmp_4: Value<std_auto_ptr_VDerived_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_auto_ptr_VBase_::constructor_4(r.clone(), {
            std_auto_ptr_VDerived_::to_std_auto_ptr_ref_VBase__14_struct_VBase(LvalueRef::bind(
                temporary!(__tmp_4, { vmake_15(__tmp_4.as_pointer(),) }),
            ))
        })
    });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"made")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let x: Value<X> = Rc::new(RefCell::new(<X>::default()));
    let b: Value<std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_5: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<X >>,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<Ptr< X > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                        fn(LvalueRef<Const<X>>) -> i32,
                    >::new(
                        X::f
                    ))))
                );
                temporary!(__tmp_6 = Rc::new(RefCell::new(x.as_pointer())));
                bind_11(
                    RvalueRef::bind(__tmp_5.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                )
            }
        }),
    );
    let mut v: i32 = {
        std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_::operator_call_2(
            LvalueRef::bind(b.as_pointer()),
        )
    };
    let c : Value<std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new({ temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_7 = Rc::new(RefCell::new(1 ))); bind_12 ( FnPtr::<fn(i32 ,i64 ,) -> i32 >::new(fn_16) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , LvalueRef ::bind ( _1_9.with(|v| v.as_pointer()) ) , ) }   } )) ;
    let mut w: i32 = {
        temporary!(__tmp_8: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new(4_i64)));
            std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ :: operator_call_2_long ( LvalueRef::bind(c .as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , )
        }
    };
    printf!(b"%d %d\n", v, w);
    let mut s: std_pointer_safety = { get_pointer_safety_13() };
    printf!(b"%d\n", (s == std_pointer_safety_relaxed) as i32);
    0
}
impl CopyAssignable for std_tuple_X_ptr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_X_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_X_ptr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_X_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = _1_9.with(|_| ());
}
