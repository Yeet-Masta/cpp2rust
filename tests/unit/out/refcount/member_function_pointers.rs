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
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub fn constructor_1 ( this: Ptr<Self> , container: LvalueRef<CxxVector<Vec<i8>> >, ) { let container = container.as_pointer(); field!(this, container_).write((( container ) ).clone() ); } pub fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); let value = value.const_cast(); CxxVector::push_back((this .with(|__s| __s . container_ .clone()) ).bind_lvalue(), ((value ).clone()).bind_lvalue_const()) ;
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
impl std_function_void__P_ptr__int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_void__P_ptr__int__::make_14_void__P_ptr__int_(RvalueRef::bind(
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
    fn make_14_void__P_ptr__int_(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_> {
        let f = f.as_pointer();
        {
            if (f.read()).is_null() {
                return Ptr::<std___cpp2rust_callable_base_void__P_ptr__int_>::null();
            }
        }
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>::zero_init(),
            );
            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::constructor_2(
                __p.clone(),
                RvalueRef::bind((f).clone()),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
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
                std_function_void__P_ref__int__::make_14_void__P_ptrref__int_(LvalueRef::bind(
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
    fn make_14_void__P_ptrref__int_(
        f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_> {
        let f = f.as_pointer();
        {
            if (f.read()).is_null() {
                return Ptr::<std___cpp2rust_callable_base_void__P_ref__int_>::null();
            }
        }
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>::zero_init(),
            );
            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind((f).clone()),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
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
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void__P_ptr__int_>, Ptr<P>, i32),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ptr__int_>,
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
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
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
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void__P_ref__int_>, LvalueRef<P>, i32),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__P_ref__int_>,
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
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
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
            call: |__this, __a0, __a1| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_, __base))), __a0,__a1,)
            },
            clone: |__this| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_, __base))), )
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
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>::zero_init(),
            );
            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind(field_ptr!(this, f_)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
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
            call: |__this, __a0, __a1| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_, __base))), __a0,__a1,)
            },
            clone: |__this| {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(offset_of_field!(std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_, __base))), )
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
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>::zero_init(),
            );
            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind(field_ptr!(this, f_)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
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
pub fn __cpp2rust_element_11(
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
pub fn get_12(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_1_ {}
thread_local!(
    pub static _1_13: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub fn constructor_1_1 ( this: Ptr<Self> , mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>> > >, bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = f.as_pointer(); let bound = bound.const_cast(); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, bound_), LvalueRef::bind((bound ).clone() )) ;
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
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub fn operator_call_2_struct_P_ref ( this: LvalueRef<Self> , args: LvalueRef<P >, ) -> LvalueRef<Const<Vec<i8> >> { let this = this.as_pointer(); let args = args.as_pointer(); return LvalueRef ::bind ( (( { std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ :: __call_4_0_struct_P_ref ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , LvalueRef ::bind ( (args ).clone() ) , ) } ) ).const_cast() ) ;
} fn __call_4_0_struct_P_ref ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , args: LvalueRef<P >, ) -> LvalueRef<Const<Vec<i8> >> { let this = this.as_pointer(); let args = args.as_pointer(); return LvalueRef ::bind ( (( { __invoke_8 ( LvalueRef ::bind ( field_ptr!(this , f_) ) , LvalueRef ::bind ( (( { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_P_ref ( LvalueRef ::bind ( (( { get_12 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) , ) } ) ).const_cast() ) ;
} }
pub fn __cpp2rust_nth_argument_14(arg: LvalueRef<P>) -> LvalueRef<P> {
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
            ({ __cpp2rust_nth_argument_14(LvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
}
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { }pub fn bind_15 ( f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>> > >, args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__{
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
pub fn mem_fn_16(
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
pub fn mem_fn_17(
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
pub fn make_unique_18(
    __return: Ptr<std_unique_ptr_P__std_default_delete_P__>,
    args_0: Ptr<i8>,
    args_1: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    std_unique_ptr_P__std_default_delete_P__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<P>::zero_init());
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            P::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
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
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        P::constructor_1(
            p.clone(),
            ParameterObject::bind(temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ann")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            30,
        )
    });
    object!(q, (P), |q| {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        P::constructor_1(
            q.clone(),
            ParameterObject::bind(temporary!(
                __tmp_2 = Rc::new(RefCell::new({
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
        temporary!(__tmp_3: Value<std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , ( std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ :: operator_call_2_struct_P_ref_struct_P_ref ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { mem_fn_16 ( MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<Const<P >>,LvalueRef<Const<P >>,) -> bool >::new(P::older) ) , ) } ) )))) , LvalueRef ::bind ( p .as_pointer() ) , LvalueRef ::bind ( q .as_pointer() ) , ) as i32 ) )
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
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({ l.call(LvalueRef::bind(p.as_pointer()),) }),
            ({
                r.call(RvalueRef::bind(temporary!(
                    __tmp_4,
                    P::constructor_1(
                        __tmp_4.as_pointer(),
                        ParameterObject::bind(temporary!(
                            __tmp_5 = Rc::new(RefCell::new({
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
        temporary!(__tmp_6: Value<Machine > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            Machine::feed(
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    Machine::constructor_1(__tmp_6.as_pointer())
                )),
                Ptr::<i8>::from_string_literal(b"xsabes1"),
            )
        })
    };
    object!(
        ops,
        (
            Map<
                Vec<i8>,
                (
                    Value<Vec<i8>>,
                    Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>
                ),
            >
        ),
        |ops| {
            temporary!(__tmp_8: Value<Box<[ (Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_7: Value<CxxInitializerList<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<std_less_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<CxxAllocator<(Value<Vec<i8>>, Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_8 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                Rc::new(RefCell::new(
                                    ({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"grow")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })
                                )),
                                Rc::new(RefCell::new(
                                    (MemberFunctionPointer::new(
                                        FnPtr::<fn(LvalueRef<P>, i32)>::new(P::grow)
                                    ))
                                ))
                            ),])))
                        )
                        .decay()),
                        1
                    )))
                );
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new(<std_less_std_basic_string_char__>::default()))
                );
                temporary!(__tmp_10 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                map_construct_19(
                    ops.clone(),
                    ParameterObject::bind(__tmp_7.as_pointer()),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
        }
    );
    {
        temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            (match (temporary!(
                __tmp_12 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"grow")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ),)
            {
                (__tmp_11,) => {
                    ({
                        (*ops.borrow_mut())
                            .subscript_move((__tmp_11), || MemberFunctionPointer::null())
                    })
                }
            }
            .read())
            .call(LvalueRef::bind(p.as_pointer()), 10)
        })
    };
    printf!(b"%d\n", { (*p.borrow()).age });
    object!(mut v, (CxxVector<P>), |v| {
        temporary!(__tmp_13: Value<Box<[ P ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_13 = Rc::new(RefCell::new(Box::<[_]>::from([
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
        temporary!(__tmp_14: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_14 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_15 = Rc::new(RefCell::new((v).end())));
            transform_20(
                ParameterObject::bind(__tmp_14.as_pointer()),
                ParameterObject::bind(__tmp_15.as_pointer()),
                ({ back_inserter_0(LvalueRef::bind(names.as_pointer())) }),
                ({
                    mem_fn_17(DataMemberPointer::from_offset(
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
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_16 = Rc::new(RefCell::new(3)));
            make_unique_18(
                u.clone(),
                Ptr::<i8>::from_string_literal(b"uni"),
                RvalueRef::bind(__tmp_16.as_pointer()),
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
    let bound : Value<std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new({ temporary!(__tmp_17: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_17 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<i8> >>>::new(P::get) ) ))); bind_15 ( RvalueRef ::bind ( __tmp_17.as_pointer() ) , LvalueRef ::bind ( _1_13.with(|v| v.as_pointer()) ) , ) } ) } )) ;
    printf!( b"%s\n" , ((( { std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ :: operator_call_2_struct_P_ref ( LvalueRef::bind(bound .as_pointer() ) , LvalueRef ::bind ( q .as_pointer() ) , ) } ) ).const_cast() .decay()) );
    object!(fn_, (std_function_void__P_ptr__int__), |fn_| {
        temporary!(__tmp_18: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<P >,i32 ,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_void__P_ptr__int__::constructor_5_1(
            fn_.clone(),
            RvalueRef::bind(temporary!(
                __tmp_18 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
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
}pub fn transform_20 ( first : ParameterObject<RandomAccessIterator<P> > , last : ParameterObject<RandomAccessIterator<P> > , out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , op : std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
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
pub fn map_construct_19(
    __return: Ptr<
        Map<
            Vec<i8>,
            (
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            ),
        >,
    >,
    list: ParameterObject<
        CxxInitializerList<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
    _a1: LvalueRef<Const<std_less_std_basic_string_char__>>,
    _a2: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
    >,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let map: Value<
        Map<
            Vec<i8>,
            (
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            ),
        >,
    > = Rc::new(RefCell::new(Map::new()));
    let _dtor_map = DestroyGuard::new(&map);
    {
        let __begin0: Value<
            Ptr<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        > = Rc::new(RefCell::new(({ (*list.upgrade().deref()).begin() })));
        let __end0: Value<
            Ptr<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        > = Rc::new(RefCell::new(({ (*list.upgrade().deref()).end() })));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )> = (*__begin0.borrow()).clone();
            {
                let __v: Value<(
                    Value<
                        BidirectionalIterator<(
                            Value<Vec<i8>>,
                            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
                        )>,
                    >,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    map_insert_21(
                        __v.as_pointer(),
                        LvalueRef::bind(map.as_pointer()),
                        LvalueRef::bind((value).clone()),
                    )
                });
            };
        }
    }
    __return.write(std::mem::take((&mut (*map.borrow_mut()))));
    return;
}
pub fn map_insert_21(
    __return: Ptr<(
        Value<
            BidirectionalIterator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
        Value<bool>,
    )>,
    self_: LvalueRef<
        Map<
            Vec<i8>,
            (
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            ),
        >,
    >,
    value: LvalueRef<
        Const<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
    >,
) {
    let self_ = self_.as_pointer();
    let value = value.const_cast();
    __return.write({
        let __entry = map_emplace_constructed::<
            (
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            ),
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
            _,
            _,
        >((
            <LvalueRef<Const<Vec<i8>>>>::bind({ (*value.upgrade().deref()).0.as_pointer() }),
            <LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>>>::bind({
                (*value.upgrade().deref()).1.as_pointer()
            }),
        ));
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        P::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
        (
            LvalueRef<Const<Vec<i8>>>,
            LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>>,
        ),
        OrphanRuleMarker,
    >
    for (
        Value<Vec<i8>>,
        Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
    )
{
    fn emplace_construct(
        a: LvalueRef<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>,
        >,
        p: Ptr<(
            Value<Vec<i8>>,
            Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
        )>,
        __args: (
            LvalueRef<Const<Vec<i8>>>,
            LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>>,
        ),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.const_cast();
        let args_3 = args_3.const_cast();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(
                Value<Vec<i8>>,
                Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<P>, i32)>>>,
            )>();
            (__p.clone()).write((
                Rc::new(RefCell::new(({ (*args_2.upgrade().deref()).clone() }))),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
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
    let _ = _1_13.with(|_| ());
}
