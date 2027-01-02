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
thread_local!(
    pub static variant_npos_2: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__Tree_ptr_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__Tree_ptr_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_variant_int__Tree_ptr_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<Ptr<Tree_>>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__Tree_ptr_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static __trivial_3: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_6: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_9: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_12: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_15: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_int__Tree_ptr_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_variant_storage_true__int__Tree_ptr_,
}
impl std_variant_int__Tree_ptr_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int__Tree_ptr_::valueless_by_exception(LvalueRef::bind(this.clone()))
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_5: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_4: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_true__int__Tree_ptr_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__int__Tree_ptr_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__int__Tree_ptr_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__int__Tree_ptr_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_true__int__Tree_ptr_ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<Ptr<Tree_>>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__int__Tree_ptr_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__Tree_ptr_::construct_1(
            std___cpp2rust_union_true__int__Tree_ptr_::rest(this.clone()),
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
pub struct std___cpp2rust_union_true__int__Tree_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__int__Tree_ptr_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__Tree_ptr_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__int__Tree_ptr_ {}
impl std___cpp2rust_union_true__Tree_ptr_ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<Ptr<Tree_>>,
    ) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__Tree_ptr_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__Tree_ptr_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__Tree_ptr_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__Tree_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__Tree_ptr_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Ptr<Tree_>> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__Tree_ptr_ {}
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
pub fn __cpp2rust_alternative_28(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__Tree_ptr_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__int__Tree_ptr_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_29(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__Tree_ptr_>>,
) -> LvalueRef<Const<Ptr<Tree_>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_30(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__Tree_ptr_::rest(all.clone())).clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_30(
    all: LvalueRef<Const<std___cpp2rust_union_true__Tree_ptr_>>,
) -> LvalueRef<Const<Ptr<Tree_>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__Tree_ptr_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__Tree_ptr_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__Tree_ptr_::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_true__int__Tree_ptr_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<Ptr<Tree_>>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__Tree_ptr_::construct_2(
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
pub struct std___cpp2rust_variant_storage_true__int__Tree_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __all: std___cpp2rust_union_true__int__Tree_ptr_,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__Tree_ptr_ {}
impl std_variant_int__Tree_ptr_ {}
impl std_variant_int__Tree_ptr_ {}
pub fn get_31(v: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if ({ std_variant_int__Tree_ptr_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_28(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_32(v: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> LvalueRef<Const<Ptr<Tree_>>> {
    let v = v.const_cast();
    if ({ std_variant_int__Tree_ptr_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_29(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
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
pub fn sum_33(node: LvalueRef<Const<std_variant_int__Tree_ptr_>>) -> i32 {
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
total += if   ( { std_variant_int__Tree_ptr_::index ( LvalueRef::bind((child ).clone()) , ) } ) == 0_usize   {   { ({ ((*self_.upgrade().deref()) . __base ).clone() }) .call (  (  { get_31 ( LvalueRef ::bind ( (child ).clone() ) , ) }   ).const_cast().read()  , ) }   } else {   { ({ ((*self_.upgrade().deref()) . __base_1 ).clone() }) .spec::<fn(LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>,Ptr< Tree_ > ,) -> i32 >(0) .call ( LvalueRef ::bind ( (self_ ).clone() ) ,  (  { get_32 ( LvalueRef ::bind ( (child ).clone() ) , ) }   ).const_cast().read()  , ) }   } ;
} } return total ;
} ) , } )) ;
    return if ({ std_variant_int__Tree_ptr_::index(LvalueRef::bind((node).clone())) }) == 0_usize {
        {
            (*visitor.borrow()).__base.call(
                ({ get_31(LvalueRef::bind((node).clone())) })
                    .const_cast()
                    .read(),
            )
        }
    } else {
        {
            (*visitor.borrow()) . __base_1 .spec::<fn(LvalueRef<Const<overload__lambda_at_explicit_object_operators_cpp_20_27____lambda_at_explicit_object_operators_cpp_21_27__ >>,Ptr< Tree_ > ,) -> i32 >(0) .call ( LvalueRef ::bind ( visitor .as_pointer() ) ,  (  { get_32 ( LvalueRef ::bind ( (node ).clone() ) , ) }   ).const_cast().read()  , )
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
            sum_33(LvalueRef::bind(__tmp_6.as_pointer()))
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
pub fn allocator_operator_EqualEqual_34(
    _a0: LvalueRef<Const<CxxAllocator<std_variant_int__Tree_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_variant_int__Tree_ptr_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_variant_int__Tree_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_int__Tree_ptr_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = variant_npos_2.with(|_| ());
    let _ = __trivial_3.with(|_| ());
    let _ = __copies_6.with(|_| ());
    let _ = __moves_9.with(|_| ());
    let _ = __copy_assigns_12.with(|_| ());
    let _ = __move_assigns_15.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_5.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_4.with(|_| ());
}
