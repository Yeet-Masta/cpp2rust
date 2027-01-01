extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static variant_npos_0: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__Tree_ptr_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        field!(this, index_).write(0_u64 as usize);
        ({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(value.read()));
    }
}
impl std_variant_int__Tree_ptr_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<Ptr<Tree_>>) {
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        field!(this, index_).write(1_u64 as usize);
        ({
            __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc(value.read()));
    }
}
thread_local!(
    static __copies_3: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_6: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_9: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_12: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_int__Tree_ptr_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__int__Tree_ptr_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_int__Tree_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_variant_int__Tree_ptr_>>) {
        let other = other.const_cast();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        field!(this, index_).write(field!(other, index_).read());
        {
            std_variant_int__Tree_ptr_::__copy_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_variant_int__Tree_ptr_>) {
        let other = other.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__Tree_ptr_>::default());
        field!(this, index_).write(field!(other, index_).read());
        {
            std_variant_int__Tree_ptr_::__move_22_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, index_).read();
    }
    pub fn emplace_13_0_int_ref_0(this: LvalueRef<Self>, args: LvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this.clone()))
        };
        ({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(args.read()));
        field!(this, index_).write(0_u64 as usize);
        return LvalueRef::bind(
            ({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read(),
        );
    }
    pub fn emplace_13_1_struct_Tree_ptrref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Ptr<Tree_>>,
    ) -> LvalueRef<Ptr<Tree_>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this.clone()))
        };
        ({
            __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc(args.read()));
        field!(this, index_).write(1_u64 as usize);
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read(),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if field!(this, index_).read() == (0_u64 as usize) {
                field!(this, index_).write(18446744073709551615 as usize);
                (({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                {
                    std_variant_int__Tree_ptr_::__destroy_20_1(LvalueRef::bind(this.clone()))
                };
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if field!(this, index_).read() == (1_u64 as usize) {
                field!(this, index_).write(18446744073709551615 as usize);
                (({
                    __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<Ptr<Tree_>>::null());
            } else {
                {
                    std_variant_int__Tree_ptr_::__destroy_20_2(LvalueRef::bind(this.clone()))
                };
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
    fn __copy_21_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Tree_ptr_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if field!(other, index_).read() == (0_u64 as usize) {
                let __rhs = Ptr::alloc(
                    ({ __cpp2rust_alternative_15(LvalueRef::bind(field_ptr!(other, __all))) })
                        .read(),
                );
                ({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                {
                    std_variant_int__Tree_ptr_::__copy_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_21_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Tree_ptr_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if field!(other, index_).read() == (1_u64 as usize) {
                let __rhs = Ptr::alloc(
                    ({
                        __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .read(),
                );
                ({
                    __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__Tree_ptr_::__copy_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_21_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Tree_ptr_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_22_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__Tree_ptr_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if field!(other, index_).read() == (0_u64 as usize) {
                let __rhs = Ptr::alloc(
                    (({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .read(),
                );
                ({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                {
                    std_variant_int__Tree_ptr_::__move_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_22_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__Tree_ptr_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if field!(other, index_).read() == (1_u64 as usize) {
                let __rhs = Ptr::alloc(
                    (({
                        __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .read(),
                );
                ({
                    __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__Tree_ptr_::__move_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_22_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__Tree_ptr_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __emplace_copy_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if field!(other, index_).read() != (0_u64 as usize) {
                {
                    std_variant_int__Tree_ptr_::__emplace_copy_23_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_int__Tree_ptr_::emplace_13_0_int_ref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind({
                            __cpp2rust_alternative_15(LvalueRef::bind(field_ptr!(other, __all)))
                        }),
                    )
                };
            }
        }
    }
    fn __emplace_copy_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if field!(other, index_).read() != (1_u64 as usize) {
                {
                    std_variant_int__Tree_ptr_::__emplace_copy_23_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_int__Tree_ptr_::emplace_13_1_struct_Tree_ptrref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind({
                            __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(
                                field_ptr!(other, __all),
                                __base
                            )))
                        }),
                    )
                };
            }
        }
    }
    fn __emplace_copy_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            {
                std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn __assign_24_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Tree_ptr_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if field!(this, index_).read() == (0_u64 as usize) {
                let __rhs =
                    ({ __cpp2rust_alternative_15(LvalueRef::bind(field_ptr!(other, __all))) })
                        .read();
                (({ __cpp2rust_alternative_1(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .write(__rhs);
            } else {
                {
                    std_variant_int__Tree_ptr_::__assign_24_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_24_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Tree_ptr_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if field!(this, index_).read() == (1_u64 as usize) {
                let __rhs = ({
                    __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __all),
                        __base
                    )))
                })
                .read();
                (({
                    __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .write(__rhs);
            } else {
                {
                    std_variant_int__Tree_ptr_::__assign_24_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_24_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Tree_ptr_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
}
impl Destructible for std_variant_int__Tree_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_variant_int__Tree_ptr_::__destroy_20_0(LvalueRef::bind(this.clone()))
        };
    }
}
impl CopyAssignable for std_variant_int__Tree_ptr_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__Tree_ptr_>>,
    ) -> LvalueRef<std_variant_int__Tree_ptr_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if { field!(this, index_).read() } == { field!(other, index_).read() } {
            {
                std_variant_int__Tree_ptr_::__assign_24_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std_variant_int__Tree_ptr_::__emplace_copy_23_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__int__Tree_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__Tree_ptr_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl std___cpp2rust_alternatives_0__int__Tree_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__Tree_ptr_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__Tree_ptr_ {
                __base: <std___cpp2rust_alternatives_1__Tree_ptr_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__Tree_ptr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Ptr<Tree_>>,
}
impl std___cpp2rust_alternatives_1__Tree_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__Tree_ptr_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__Tree_ptr_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<Ptr<Tree_>>::null(),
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
pub fn __cpp2rust_alternative_1(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__Tree_ptr_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_2(
    all: LvalueRef<std___cpp2rust_alternatives_1__Tree_ptr_>,
) -> LvalueRef<Ptr<Ptr<Tree_>>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_15(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__Tree_ptr_>>,
) -> Ptr<i32> {
    let all = all.const_cast();
    return field!(all, value).cloned();
}
pub fn __cpp2rust_alternative_16(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__Tree_ptr_>>,
) -> Ptr<Ptr<Tree_>> {
    let all = all.const_cast();
    return field!(all, value).cloned();
}
impl std_variant_int__Tree_ptr_ {}
impl std_variant_int__Tree_ptr_ {}
pub fn get_17(v: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if ({ std_variant_int__Tree_ptr_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind({ __cpp2rust_alternative_15(LvalueRef::bind(field_ptr!(v, __all))) });
}
pub fn get_18(v: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> LvalueRef<Const<Ptr<Tree_>>> {
    let v = v.const_cast();
    if ({ std_variant_int__Tree_ptr_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind({
        __cpp2rust_alternative_16(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base)))
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: FnPtr<fn(i32) -> i32>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: FnPtr<Generic>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Tree_ {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub nodes: CxxVector<std_variant_int__Tree_ptr_>,
}
impl Tree_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Tree_>>) {
        let _a0 = _a0.const_cast();
        field!(this, value).write(field!(_a0, value).read());
        CxxVector::construct(
            field_ptr!(this, nodes),
            ((field_ptr!(_a0, nodes)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Tree_>) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
        CxxVector::construct(
            field_ptr!(this, nodes),
            ((field_ptr!(_a0, nodes)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(0_i32);
        CxxVector::construct(field_ptr!(this, nodes), ());
    }
}
pub fn sum_19(node: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> i32 {
    let node = node.const_cast();
    let visitor : Value<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ > = Rc::new(RefCell::new(overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ { __base : FnPtr::<fn(i32 ,) -> i32 >::new ( | mut leaf : i32 , | -> i32 { { return leaf ;
} } ) , __base_1 : lambda! ( Generic , { } , | self_: LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>, mut tree : Ptr< Tree_ > , | -> i32 { let self_ = self_.const_cast(); let mut total : i32 = field!(tree , value).read() ;
;
;
{ ;
let __begin2 : Value<RandomAccessIterator<std_variant_int__Tree_ptr_> > = Rc::new(RefCell::new(((*tree .upgrade().deref()) . nodes ).begin() )) ;
;
;
let __end2 : Value<RandomAccessIterator<std_variant_int__Tree_ptr_> > = Rc::new(RefCell::new(((*tree .upgrade().deref()) . nodes ).end() )) ;
;
;
'loop_: for _ in Iterator::new( (__begin2 .as_pointer() ).bind_lvalue() , (__end2 .as_pointer() ).bind_lvalue_const() ) { let child : Ptr< std_variant_int__Tree_ptr_ > = (Indirection::indirection((__begin2 .as_pointer() ).bind_lvalue_const())).as_pointer() ;
;
;
total += if   ( { std_variant_int__Tree_ptr_::index ( LvalueRef::bind((child ).clone()) , ) } ) == 0_usize   {   { ({ ((*self_.upgrade().deref()) . __base ).clone() }) .call (  (  { get_17 ( LvalueRef ::bind ( (child ).clone() ) , ) }   ).const_cast().read()  , ) }   } else {   { ({ ((*self_.upgrade().deref()) . __base_1 ).clone() }) .spec::<fn(LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>,Ptr< Tree_ > ,) -> i32 >(0) .call ( LvalueRef ::bind ( (self_ ).clone() ) ,  (  { get_18 ( LvalueRef ::bind ( (child ).clone() ) , ) }   ).const_cast().read()  , ) }   } ;
} } return total ;
} ) , } )) ;
    return if ({ std_variant_int__Tree_ptr_::index(LvalueRef::bind((node).clone())) }) == 0_usize {
        {
            (*visitor.borrow()).__base.call(
                ({ get_17(LvalueRef::bind((node).clone())) })
                    .const_cast()
                    .read(),
            )
        }
    } else {
        {
            (*visitor.borrow()) . __base_1 .spec::<fn(LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>,Ptr< Tree_ > ,) -> i32 >(0) .call ( LvalueRef ::bind ( visitor .as_pointer() ) ,  (  { get_18 ( LvalueRef ::bind ( (node ).clone() ) , ) }   ).const_cast().read()  , )
        }
    };
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub v: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
impl CopyAssignable for A {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read() + 5);
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for A {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<A>) -> LvalueRef<A> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read() + 10);
        field!(o, v).write(-1_i32);
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    #[byte_size(4)]
    pub a: A,
}
impl S {
    pub fn copy_assign(self_: LvalueRef<S>, _a1: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let self_ = self_.as_pointer();
        let _a1 = _a1.const_cast();
        assign!(*field_ptr!(self_, a) = *field_ptr!(_a1, a));
        return LvalueRef::bind((self_).clone());
    }
    pub fn move_assign(self_: LvalueRef<S>, _a1: RvalueRef<S>) -> LvalueRef<S> {
        let self_ = self_.as_pointer();
        let _a1 = _a1.as_pointer();
        assign!(*field_ptr!(self_, a) = RvalueRef(*field_ptr!(_a1, a)));
        return LvalueRef::bind((self_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(4)]
pub struct W {
    #[offset(0)]
    pub w: i32,
}
impl W {
    pub fn copy_assign(self_: LvalueRef<W>, o: LvalueRef<Const<W>>) -> LvalueRef<W> {
        let self_ = self_.as_pointer();
        let o = o.const_cast();
        field!(self_, w).write(field!(o, w).read() * 2);
        return LvalueRef::bind((self_).clone());
    }
    pub fn operator_add_assign(self_: LvalueRef<W>, mut n: i32) -> LvalueRef<W> {
        let self_ = self_.as_pointer();
        {
            field!(self_, w).with_mut(|__v| *__v = *__v + n)
        };
        return LvalueRef::bind((self_).clone());
    }
    pub fn operator_eq(a: LvalueRef<Const<W>>, b: LvalueRef<Const<W>>) -> bool {
        let a = a.const_cast();
        let b = b.const_cast();
        return { field!(a, w).read() } == { field!(b, w).read() };
    }
    pub fn operator_index(a: LvalueRef<Const<W>>, mut i: i32) -> i32 {
        let a = a.const_cast();
        return { field!(a, w).read() } + { i };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(inner, Tree_, |inner| {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<Box<[ std_variant_int__Tree_ptr_ ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        {
            (field_ptr!(inner.clone(), value)).write(5);
            CxxVector::construct(
                field_ptr!(inner.clone(), nodes),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_0, {
                        std_variant_int__Tree_ptr_::constructor_4_1(
                            __tmp_0.as_pointer().decay().offset(0),
                            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(1)))),
                        );
                        std_variant_int__Tree_ptr_::constructor_4_1(
                            __tmp_0.as_pointer().decay().offset(1),
                            RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(2)))),
                        );
                    })
                    .decay(),
                    2,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
        }
    });
    object!(outer, Tree_, |outer| {
        temporary!(__tmp_4: Value<Ptr< Tree_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Box<[ std_variant_int__Tree_ptr_ ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        {
            (field_ptr!(outer.clone(), value)).write(10);
            CxxVector::construct(
                field_ptr!(outer.clone(), nodes),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_3, {
                        std_variant_int__Tree_ptr_::constructor_4_2(
                            __tmp_3.as_pointer().decay().offset(0),
                            RvalueRef::bind(temporary!(
                                __tmp_4 = Rc::new(RefCell::new(inner.as_pointer()))
                            )),
                        );
                        std_variant_int__Tree_ptr_::constructor_4_1(
                            __tmp_3.as_pointer().decay().offset(1),
                            RvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(3)))),
                        );
                    })
                    .decay(),
                    2,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
        }
    });
    {
        temporary!(__tmp_7: Value<Ptr< Tree_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_variant_int__Tree_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            temporary!(
                __tmp_6,
                std_variant_int__Tree_ptr_::constructor_4_2(
                    __tmp_6.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_7 = Rc::new(RefCell::new(outer.as_pointer()))
                    ))
                )
            );
            sum_19(LvalueRef::bind(__tmp_6.as_pointer()))
        })
    };
    object!(s0, S, |s0| {
        A::constructor_1(field_ptr!(s0.clone(), a), 0);
    });
    object!(s1, S, |s1| {
        A::constructor_1(field_ptr!(s1.clone(), a), 5);
    });
    S::copy_assign(
        LvalueRef::bind(s0.as_pointer()),
        LvalueRef::bind(s1.as_pointer()),
    );
    printf!(b"%d %d\n", { (*s0.borrow()).a.v }, { (*s1.borrow()).a.v });
    {
        temporary!(__tmp_8: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8, {
                A::constructor_1(field_ptr!(__tmp_8.as_pointer(), a), 5);
            });
            S::move_assign(
                LvalueRef::bind(s0.as_pointer()),
                RvalueRef::bind(__tmp_8.as_pointer()),
            )
        }
    };
    printf!(b"%d\n", { (*s0.borrow()).a.v });
    S::move_assign(
        LvalueRef::bind(s0.as_pointer()),
        RvalueRef::bind(s1.as_pointer()),
    );
    printf!(b"%d %d\n", { (*s0.borrow()).a.v }, { (*s1.borrow()).a.v });
    let a: Value<W> = Rc::new(RefCell::new(W { w: 1 }));
    let b: Value<W> = Rc::new(RefCell::new(W { w: 4 }));
    W::copy_assign(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    W::operator_add_assign(LvalueRef::bind(a.as_pointer()), 3);
    printf!(
        b"%d %d %d\n",
        { (*a.borrow()).w },
        ({
            W::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32,
        { W::operator_index(LvalueRef::bind(a.as_pointer()), 2,) }
    );
    let fact: Value<FnPtr<Generic>> =
        Rc::new(RefCell::new(lambda!(Generic, {}, |self_: FnPtr<
            Generic,
        >,
                                                   mut n: i32|
         -> i32 {
            let self_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(self_));
            return if n < 2 {
                1
            } else {
                n * ({
                    ({ ((*self_.borrow()).copy_from()).clone() })
                        .spec::<fn(FnPtr<Generic>, i32) -> i32>(0)
                        .call({ (*self_.borrow()).copy_from() }, n - 1)
                })
            };
        })));
    printf!(b"%d\n", {
        ({ ((*fact.borrow()).copy_from()).clone() })
            .spec::<fn(FnPtr<Generic>, i32) -> i32>(0)
            .call({ (*fact.borrow()).copy_from() }, 5)
    });
    0
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_variant_int__Tree_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_variant_int__Tree_ptr_::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_int__Tree_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_variant_int__Tree_ptr_::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl MoveAssignable for std_variant_int__Tree_ptr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Tree_ptr_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = variant_npos_0.with(|_| ());
    let _ = __copies_3.with(|_| ());
    let _ = __moves_6.with(|_| ());
    let _ = __copy_assigns_9.with(|_| ());
    let _ = __move_assigns_12.with(|_| ());
}
