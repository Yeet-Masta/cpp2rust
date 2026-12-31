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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<Vec<i8>>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<Vec<i8>> >, ) { let container = container.as_pointer(); field!(this, container_).write((( container ) ).clone() ); } pub fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); let value = value.const_cast(); CxxVector::push_back((this .with(|__s| __s . container_ .clone()) ).bind_lvalue(), ((value ).clone()).bind_lvalue_const()) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<i8>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<
        Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>>>,
    >,
    object: LvalueRef<P>,
    args: LvalueRef<P>,
) -> bool {
    let f = f.const_cast();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return ({
        (f.read()).call(
            LvalueRef::bind((object).clone()),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn __cpp2rust_invoke_memfun_ref_2(
    f: LvalueRef<
        MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<i8>>>>>,
    >,
    object: LvalueRef<P>,
) -> LvalueRef<Const<Vec<i8>>> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind(({ (f.read()).call(LvalueRef::bind((object).clone())) }).const_cast());
}
pub fn __cpp2rust_invoke_memfun_ref_3(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    object: LvalueRef<P>,
    args: RvalueRef<i32>,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object).clone()), (args.read())) });
    return;
}
pub fn __cpp2rust_invoke_memfun_deref_4(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    object: RvalueRef<Ptr<P>>,
    args: RvalueRef<i32>,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object.read())), (args.read())) });
    return;
}
pub fn __cpp2rust_invoke_memobj_ref_5(
    f: LvalueRef<Const<DataMemberPointer>>,
    object: LvalueRef<P>,
) -> LvalueRef<Vec<i8>> {
    let f = f.const_cast();
    let object = object.as_pointer();
    return LvalueRef::bind((object).member::<Vec<i8>>((f.read())));
}
pub fn __invoke_6(
    f: LvalueRef<
        Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>>>,
    >,
    args_1: LvalueRef<P>,
    args_2: LvalueRef<P>,
) -> bool {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return ({
                __cpp2rust_invoke_memfun_ref_1(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            });
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: LvalueRef<P>,
) -> LvalueRef<Vec<i8>> {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_5(
                                LvalueRef::bind((f).clone()),
                                LvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    f: LvalueRef<
        MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<i8>>>>>,
    >,
    args: LvalueRef<P>,
) -> LvalueRef<Const<Vec<i8>>> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            return LvalueRef::bind(
                ({
                    __cpp2rust_invoke_memfun_ref_2(
                        LvalueRef::bind((f).clone()),
                        LvalueRef::bind((args).clone()),
                    )
                })
                .const_cast(),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    args_1: RvalueRef<Ptr<P>>,
    args_2: RvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_4(
                        LvalueRef::bind((f).clone()),
                        RvalueRef::bind((args_1).clone()),
                        RvalueRef::bind((args_2).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_10(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    args_1: LvalueRef<P>,
    args_2: RvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            ({
                __cpp2rust_invoke_memfun_ref_3(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            });
            return;
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
impl std_function_void__P_ptr__int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_void__P_ptr__int__::make_17_void__P_ptr__int_(RvalueRef::bind(
                    (f).clone(),
                ))
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void__P_ptr__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>,
}
impl std_function_void__P_ptr__int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args_0: Ptr<P>, mut args_1: i32) {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        ({
            std___cpp2rust_callable_base_void__P_ptr__int_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                (args_0).clone(),
                args_1,
            )
        });
        return;
    }
    fn make_17_void__P_ptr__int_(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_> {
        let f = f.as_pointer();
        {
            if (f.read()).is_null() {
                return Ptr::<std___cpp2rust_callable_base_void__P_ptr__int_>::null();
            }
        }
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_void__P_ptr__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_void__P_ref__int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_void__P_ref__int__::make_17_void__P_ptrref__int_(LvalueRef::bind(
                    (f).clone(),
                ))
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void__P_ref__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void__P_ref__int_>,
}
impl std_function_void__P_ref__int__ {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.callable_.clone())).is_null());
    }
    fn make_17_void__P_ptrref__int_(
        f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_> {
        let f = f.as_pointer();
        {
            if (f.read()).is_null() {
                return Ptr::<std___cpp2rust_callable_base_void__P_ref__int_>::null();
            }
        }
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::constructor_1(__p.clone(), LvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_void__P_ref__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_void__P_ptr__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__P_ptr__int__VTable>,
}
pub struct std___cpp2rust_callable_base_void__P_ptr__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void__P_ptr__int_>, Ptr<P>, i32),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__P_ptr__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ptr__int__VTable =
        std___cpp2rust_callable_base_void__P_ptr__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__P_ptr__int_>(
                c"St24__cpp2rust_callable_baseIvJP1PiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ptr__int_>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__P_ptr__int_>,
        __a0: Ptr<P>,
        __a1: i32,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0, __a1)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__P_ptr__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_void__P_ptr__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__P_ptr__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__P_ptr__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__P_ptr__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ptr__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ptr__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__P_ptr__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ptr__int_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_void__P_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__P_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_void__P_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void__P_ref__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void__P_ref__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void__P_ref__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void__P_ref__int_>, LvalueRef<P>, i32),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__P_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ref__int__VTable =
        std___cpp2rust_callable_base_void__P_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__P_ref__int_>(
                c"St24__cpp2rust_callable_baseIvJR1PiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ref__int_>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__P_ref__int_>,
        __a0: LvalueRef<P>,
        __a1: i32,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0, __a1)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__P_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_base_void__P_ref__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_void__P_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void__P_ref__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__P_ref__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__P_ref__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__P_ref__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ref__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__P_ref__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ref__int_::__VTABLE_0,
        ));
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
#[byte_size(24)]
pub struct std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void__P_ptr__int_,
    #[offset(8)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>,
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ptr__int__VTable =
        std___cpp2rust_callable_base_void__P_ptr__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(
                c"St19__cpp2rust_callableIM1PFviEvJPS0_iEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ptr__int_>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_, __base))), __a0,__a1,)
            },
            clone: |__this| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
        __a0: Ptr<P>,
        __a1: i32,
    ) {
        std___cpp2rust_callable_base_void__P_ptr__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_> {
        std___cpp2rust_callable_base_void__P_ptr__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void__P_ptr__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void__P_ptr__int_>
    for std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>
    for std___cpp2rust_callable_base_void__P_ptr__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>,
    ) -> Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(
                offset_of_field!(
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>>,
    ) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn call(this: LvalueRef<Self>, args_0: Ptr<P>, args_1: i32) {
        let this = this.as_pointer();
        let args_0: Value<Ptr<P>> = Rc::new(RefCell::new(args_0));
        let args_1: Value<i32> = Rc::new(RefCell::new(args_1));
        {
            ({
                __invoke_9(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    RvalueRef::bind(args_0.as_pointer()),
                    RvalueRef::bind(args_1.as_pointer()),
                )
            });
            return;
        }
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_11(Ptr::<i8>::from_string_literal(b"M1PFviE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void__P_ref__int_,
    #[offset(8)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>,
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ref__int__VTable =
        std___cpp2rust_callable_base_void__P_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(
                c"St19__cpp2rust_callableIM1PFviEvJRS0_iEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ref__int_>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_, __base))), __a0,__a1,)
            },
            clone: |__this| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
        __a0: LvalueRef<P>,
        __a1: i32,
    ) {
        std___cpp2rust_callable_base_void__P_ref__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_> {
        std___cpp2rust_callable_base_void__P_ref__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void__P_ref__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void__P_ref__int_>
    for std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>
    for std___cpp2rust_callable_base_void__P_ref__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void__P_ref__int_>,
    ) -> Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(
                offset_of_field!(
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>>,
    ) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void__P_ref__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn call(this: LvalueRef<Self>, args_0: LvalueRef<P>, args_1: i32) {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1: Value<i32> = Rc::new(RefCell::new(args_1));
        {
            ({
                __invoke_10(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    LvalueRef::bind((args_0).clone()),
                    RvalueRef::bind(args_1.as_pointer()),
                )
            });
            return;
        }
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_11(Ptr::<i8>::from_string_literal(b"M1PFviE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void__P_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void__P_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_1_,
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_1_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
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
pub fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = values.const_cast();
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
pub fn get_13(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_12(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_14(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
    args: LvalueRef<
        Const<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_15(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___::constructor_2_2(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_16(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
    args: RvalueRef<(
        Value<Vec<i8>>,
        Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    )>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_17(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___,
    >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_18(
    __return: Ptr<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_19(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_20(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_22(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__ {
    pub fn key(
        value: LvalueRef<
            Const<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_:
        Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_1_ {}
libcc2rs::shared_static!(
    pub static _1_23: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>> > >, bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = f.as_pointer(); let bound = bound.const_cast(); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, bound_), LvalueRef::bind((bound ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<i8>>>>>,
    #[offset(16)]
    #[byte_size(1)]
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub fn operator_call_2_struct_P_ref ( this: LvalueRef<Self> , args: LvalueRef<P >, ) -> LvalueRef<Const<Vec<i8> >> { let this = this.as_pointer(); let args = args.as_pointer(); return LvalueRef ::bind ( (( { std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__::__call_4_0_struct_P_ref ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , LvalueRef ::bind ( (args ).clone() ) , ) } ) ).const_cast() ) ;
} fn __call_4_0_struct_P_ref ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , args: LvalueRef<P >, ) -> LvalueRef<Const<Vec<i8> >> { let this = this.as_pointer(); let args = args.as_pointer(); return LvalueRef ::bind ( (( { __invoke_8 ( LvalueRef ::bind ( field_ptr!(this , f_) ) , LvalueRef ::bind ( (( { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_P_ref ( LvalueRef ::bind ( (( { get_13 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) , ) } ) ).const_cast() ) ;
} }
pub fn __cpp2rust_nth_argument_24(arg: LvalueRef<P>) -> LvalueRef<P> {
    let arg = arg.as_pointer();
    {
        return LvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_P_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub fn get_1_struct_P_ref(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: LvalueRef<P>,
    ) -> LvalueRef<P> {
        let _a0 = _a0.const_cast();
        let args = args.as_pointer();
        return LvalueRef::bind(
            ({ __cpp2rust_nth_argument_24(LvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
}
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { }pub fn bind_25 ( f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>> > >, args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__{
    let f = f.as_pointer();
    let args = args.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), LvalueRef::bind((args ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ {
    #[offset(0)]
    #[byte_size(16)]
    member_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>>,
}
impl std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut member: MemberFunctionPointer<
            FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
        >,
    ) {
        field!(this, member_).write((member).clone());
    }
    pub fn operator_call_2_struct_P_ref_struct_P_ref(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<P>,
        args_1: LvalueRef<P>,
    ) -> bool {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return ({
            __invoke_6(
                LvalueRef::bind(field_ptr!(this, member_)),
                LvalueRef::bind((args_0).clone()),
                LvalueRef::bind((args_1).clone()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    member_: DataMemberPointer,
}
impl std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ {
    pub fn constructor_1(this: Ptr<Self>, mut member: DataMemberPointer) {
        field!(this, member_).write(member);
    }
    pub fn operator_call_2_struct_P_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<P>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        let args = args.as_pointer();
        return LvalueRef::bind(
            ({
                __invoke_7(
                    LvalueRef::bind(field_ptr!(this, member_)),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
pub fn mem_fn_26(
    mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>>,
) -> std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_::constructor_1(
            __v.as_pointer(),
            (member).clone(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn mem_fn_27(
    mut member: DataMemberPointer,
) -> std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_::constructor_1(
            __v.as_pointer(),
            member,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<
            Const<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<i8>>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write(MemberFunctionPointer::null());
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(80)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(48)]
    pub value: (
        Value<Vec<i8>>,
        Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___,
        >,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_28(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_29(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_30(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_31(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_33(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_31((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_32((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_32((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_31((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl
    std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_
{
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(
        Value<Vec<i8>>,
        Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    )> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(
        Value<Vec<i8>>,
        Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    )> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base))) , value) ) ;
    }    pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >{
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_{
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_34(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<Vec<i8>>,
        Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int___ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_34 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int__ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_29 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_33 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int___ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int___ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) > , mut last : Ptr< (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int___ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int___ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int__ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___void__P_ptr__int___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___void__P_ptr__int___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_> for std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_ > ) -> Ptr< std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____>(offset_of_field!(std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____, __base))) } }
impl std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> > > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_5: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(((*((*temporary!(__tmp_5, ( { std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_5.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_6: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_6 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int_____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_P_ {}
impl std_default_delete_P_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<P>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((40usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_P_ptr__std_default_delete_P___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<P>,
}
impl std___unique_ptr_data_P_ptr__std_default_delete_P___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<P>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<P>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_P_> =
            Rc::new(RefCell::new(<std_default_delete_P_>::default()));
        std_default_delete_P_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_P__std_default_delete_P__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<P>) {
        std___unique_ptr_data_P_ptr__std_default_delete_P___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_P__std_default_delete_P__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_P_ptr__std_default_delete_P___true_,
}
impl std_unique_ptr_P__std_default_delete_P__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
}
impl Destructible for std_unique_ptr_P__std_default_delete_P__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_P_ptr__std_default_delete_P___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<P>::null());
    }
}
pub fn make_unique_35(
    __return: Ptr<std_unique_ptr_P__std_default_delete_P__>,
    args_0: Ptr<i8>,
    args_1: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    std_unique_ptr_P__std_default_delete_P__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<P as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            P::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        let mut __bytes = (args_0).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                (args_1.read()),
            )
        };
        __p
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct P {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(32)]
    pub age: i32,
}
impl P {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>, mut a: i32) {
        let n = n.as_pointer();
        field!(this, name).write((*n.upgrade().deref()).clone());
        field!(this, age).write(a);
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, name).as_pointer());
    }
    pub fn older(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.age) } > { o.with(|__s| __s.age) });
    }
    pub fn grow(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_pointer();
        {
            field!(this, age).with_mut(|__v| *__v = *__v + n)
        };
    }
    pub fn self_(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn refq_6(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
    pub fn refq_7(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 2;
    }
    pub fn st(mut x: i32) -> i32 {
        return x;
    }
    pub fn operator_add(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.age) + x);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, age).write({ (*_a0.upgrade().deref()).age });
    }
    pub fn as_9_double(this: LvalueRef<Const<Self>>, mut x: f64) -> f64 {
        let this = this.const_cast();
        return (x + (this.with(|__s| __s.age) as f64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct Machine {
    #[offset(0)]
    state_: i32,
    #[offset(8)]
    #[byte_size(16)]
    current_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Machine>, i8)>>,
    #[offset(24)]
    #[byte_size(32)]
    log_: Vec<i8>,
}
impl Machine {
    fn idle(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        if ((c as i32) == (('s' as i8) as i32)) {
            field!(this, current_).write(MemberFunctionPointer::new(FnPtr::<
                fn(LvalueRef<Machine>, i8),
            >::new(
                Machine::running
            )));
            {
                let __s = (Ptr::<i8>::from_string_literal(b"start ")).to_c_bytes();
                field!(this, log_).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
            };
        }
    }
    fn running(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        field!(this, state_).with_mut(|__v| {
            __v.prefix_inc();
        });
        if ((c as i32) == (('e' as i8) as i32)) {
            field!(this, current_).write(MemberFunctionPointer::new(FnPtr::<
                fn(LvalueRef<Machine>, i8),
            >::new(
                Machine::idle
            )));
            {
                let __s = (Ptr::<i8>::from_string_literal(b"end ")).to_c_bytes();
                field!(this, log_).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
            };
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, state_).write(0);
        field!(this, current_).write(MemberFunctionPointer::new(FnPtr::<
            fn(LvalueRef<Machine>, i8),
        >::new(Machine::idle)));
        field!(this, log_).write(vec![0]);
    }
    pub fn feed(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        'loop_: while ((s.read()) != 0) {
            ({
                ({ ((*this.upgrade().deref()).current_).clone() })
                    .call(LvalueRef::bind((this).clone()), (s.postfix_inc().read()))
            });
        }
        printf!(
            b"%d %s\n",
            this.with(|__s| __s.state_),
            (field_ref!(this, log_).decay())
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Machine>) {
        let _a0 = _a0.as_pointer();
        field!(this, state_).write({ (*_a0.upgrade().deref()).state_ });
        field!(this, current_).write({ (*_a0.upgrade().deref()).current_.clone() });
        field!(this, log_).write(field!(_a0, log_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Conv {}
impl Conv {
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 5;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, (P), |p| {
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        P::constructor_1(
            p.clone(),
            ParameterObject::bind(temporary!(
                __tmp_8 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ann")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            30,
        )
    });
    object!(q, (P), |q| {
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        P::constructor_1(
            q.clone(),
            ParameterObject::bind(temporary!(
                __tmp_9 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"bob")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            25,
        )
    });
    let mut g: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<i8>>>>> =
        MemberFunctionPointer::new(
            FnPtr::<fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<i8>>>>::new(P::get),
        );
    printf!(
        b"%s %s\n",
        (({ g.call(LvalueRef::bind(p.as_pointer()),) })
            .const_cast()
            .decay()),
        (({ g.call(LvalueRef::bind(q.as_pointer()),) })
            .const_cast()
            .decay())
    );
    let mut grow: MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<P>, i32)>::new(P::grow));
    ({ grow.call(LvalueRef::bind(p.as_pointer()), 4) });
    let mut ptr: Ptr<P> = (q.as_pointer());
    ({ grow.call(LvalueRef::bind((ptr).clone()), 2) });
    printf!(b"%d %d\n", { (*p.borrow()).age }, { (*q.borrow()).age });
    {
        temporary!(__tmp_10: Value<std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ :: operator_call_2_struct_P_ref_struct_P_ref ( LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(( { mem_fn_26 ( MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<Const<P >>,LvalueRef<Const<P >>,) -> bool >::new(P::older) ) , ) } ) )))) , LvalueRef ::bind ( p .as_pointer() ) , LvalueRef ::bind ( q .as_pointer() ) , )
            }) as i32)
        )
    };
    let mut s: MemberFunctionPointer<FnPtr<fn(LvalueRef<P>) -> LvalueRef<P>>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<P>) -> LvalueRef<P>>::new(P::self_));
    field!(
        ({ s.call(LvalueRef::bind(p.as_pointer()),) }).as_pointer(),
        age
    )
    .write(1);
    printf!(b"%d\n", { (*p.borrow()).age });
    let mut l: MemberFunctionPointer<FnPtr<fn(LvalueRef<P>) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<P>) -> i32>::new(P::refq_6));
    let mut r: MemberFunctionPointer<FnPtr<fn(RvalueRef<P>) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(RvalueRef<P>) -> i32>::new(P::refq_7));
    {
        temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({ l.call(LvalueRef::bind(p.as_pointer()),) }),
            ({
                r.call(RvalueRef::bind(temporary!(
                    __tmp_11,
                    P::constructor_1(
                        __tmp_11.as_pointer(),
                        ParameterObject::bind(temporary!(
                            __tmp_12 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        1
                    )
                )))
            })
        )
    };
    let mut as_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>, f64) -> f64>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<P>>, f64) -> f64>::new(
            P::as_9_double,
        ));
    printf!(
        b"%.1f\n",
        ({ as_.call(LvalueRef::bind(p.as_pointer()), 1.5_f64,) })
    );
    let mut plus: MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<P>, i32) -> i32>::new(P::operator_add));
    printf!(
        b"%d\n",
        ({ plus.call(LvalueRef::bind(p.as_pointer()), 3,) })
    );
    {
        temporary!(__tmp_13: Value<Machine > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            Machine::feed(
                LvalueRef::bind(temporary!(
                    __tmp_13,
                    Machine::constructor_1(__tmp_13.as_pointer())
                )),
                Ptr::<i8>::from_string_literal(b"xsabes1"),
            )
        })
    };
    object!(ops, (std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ), |ops| { temporary!(__tmp_15: Value<Box<[ (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_14: Value<CxxInitializerList<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::constructor_11(ops.clone(), ParameterObject::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_15 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"grow" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<P >,i32 ,)>::new(P::grow) ) )))) , ] ) ))).decay() ), 1) )))) )  });
    {
        temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            ((( { temporary!(__tmp_16 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"grow" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ :: operator_index_4 ( LvalueRef::bind(ops .as_pointer() ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) ).as_pointer().read()) .call ( LvalueRef ::bind ( p .as_pointer() ) , 10 , )
        })
    };
    printf!(b"%d\n", { (*p.borrow()).age });
    object!(mut v, (CxxVector<P>), |v| {
        temporary!(__tmp_17: Value<Box<[ P ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_17 = Rc::new(RefCell::new(Box::<[_]>::from([
                        (*p.borrow()).clone(),
                        (*q.borrow()).clone(),
                    ])))
                )
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(names, (CxxVector<Vec<i8>>), |names| CxxVector::construct(
        (names.clone()),
        ()
    ));
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_18 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_19 = Rc::new(RefCell::new((v).end())));
            transform_36(
                ParameterObject::bind(__tmp_18.as_pointer()),
                ParameterObject::bind(__tmp_19.as_pointer()),
                ({ back_inserter_0(LvalueRef::bind(names.as_pointer())) }),
                ({
                    mem_fn_27(DataMemberPointer::from_offset(
                        offset_of_field!(P, name) as isize
                    ))
                }),
            )
        })
    };
    printf!(
        b"%s %s\n",
        (({ (*names.borrow()).element((0_usize)) }).decay()),
        (({ (*names.borrow()).element((1_usize)) }).decay())
    );
    object!(u, (std_unique_ptr_P__std_default_delete_P__), |u| {
        temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_20 = Rc::new(RefCell::new(3)));
            make_unique_35(
                u.clone(),
                Ptr::<i8>::from_string_literal(b"uni"),
                RvalueRef::bind(__tmp_20.as_pointer()),
            )
        })
    });
    printf!(
        b"%s\n",
        (({
            g.call(LvalueRef::bind(
                (({
                    std_unique_ptr_P__std_default_delete_P__::operator_deref(LvalueRef::bind(
                        u.as_pointer(),
                    ))
                })
                .as_pointer()),
            ))
        })
        .const_cast()
        .decay())
    );
    let bound : Value<std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new({ temporary!(__tmp_21: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_21 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>>::new(P::get) ) ))); bind_25 ( RvalueRef ::bind ( __tmp_21.as_pointer() ) , LvalueRef ::bind ( _1_23.with(|v| v.as_pointer()) ) , ) } ) } )) ;
    printf!( b"%s\n" , ((( { std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ :: operator_call_2_struct_P_ref ( LvalueRef::bind(bound .as_pointer() ) , LvalueRef ::bind ( q .as_pointer() ) , ) } ) ).const_cast() .decay()) );
    object!(fn_, (std_function_void__P_ptr__int__), |fn_| {
        temporary!(__tmp_22: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_void__P_ptr__int__::constructor_5_1(
            fn_.clone(),
            RvalueRef::bind(temporary!(
                __tmp_22 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                    fn(LvalueRef<P>, i32),
                >::new(
                    P::grow
                ))))
            )),
        )
    });
    std_function_void__P_ptr__int__::operator_call(
        LvalueRef::bind(fn_.as_pointer()),
        (q.as_pointer()),
        3,
    );
    printf!(b"%d\n", { (*q.borrow()).age });
    let none: Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>> =
        Rc::new(RefCell::new(MemberFunctionPointer::null()));
    object!(
        empty,
        std_function_void__P_ref__int__::constructor_5_1(LvalueRef::bind(none.as_pointer()))
    );
    printf!(
        b"%d %d\n",
        { (!(!(*none.borrow()).is_null()) as i32) },
        (!({ std_function_void__P_ref__int__::to_bool(LvalueRef::bind(empty.as_pointer()),) })
            as i32)
    );
    let mut same: bool =
        (grow == MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<P>, i32)>::new(P::grow)));
    printf!(b"%d\n", (same as i32));
    0
}pub fn transform_36 ( first : ParameterObject<RandomAccessIterator<P> > , last : ParameterObject<RandomAccessIterator<P> > , out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , op : std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out : Value<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ >  = Rc::new(RefCell::new(out)) ;
    let op: Value<std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (( { std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ :: operator_call_2_struct_P_ref ( LvalueRef::bind(op .as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ).as_pointer() ) , ) ;
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn type_info_of_11(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_37> = (*first_38.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ({
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0)
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = node.with(|__s| __s.next.clone());
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_37 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_38.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_38.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_38.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_37 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_37>,
}
libcc2rs::shared_static!(
    static first_38: Value<Ptr<Node_37>> = Rc::new(RefCell::new(Ptr::<Node_37>::null()));
);
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        P::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_void__P_ptr__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ptr__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__P_ptr__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ptr__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_void__P_ref__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__P_ref__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ref__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_P__std_default_delete_P__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_P__std_default_delete_P__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = _1_23.with(|_| ());
}
