extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memobj_ref_0(
    f: LvalueRef<Const<DataMemberPointer>>,
    object: LvalueRef<Point_1>,
) -> LvalueRef<i32> {
    let f = f.const_cast();
    let object = object.as_pointer();
    return LvalueRef::bind((object).member::<i32>((f.read())));
}
pub fn __cpp2rust_invoke_memobj_deref_2(
    f: LvalueRef<Const<DataMemberPointer>>,
    object: RvalueRef<Ptr<Point_1>>,
) -> LvalueRef<i32> {
    let f = f.const_cast();
    let object = object.as_pointer();
    return LvalueRef::bind((object.read()).member::<i32>((f.read())));
}
pub fn __invoke_3(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({ (f.read()).call((args_1.read()), (args_2.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({ (f.read()).call((args_1.read()), (args_2.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(
    f: LvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .call(LvalueRef::bind((args_1).clone()), (args_2.read()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    f: LvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .call(LvalueRef::bind((args_1).clone()), (args_2.read()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({ (f.read()).call((args_1.read()), (args_2.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({ (f.read()).call((args_1.read()), (args_2.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>>,
    args_1: LvalueRef<Vec<i8>>,
    args_2: Ptr<i8>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    {
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new((*args_1.upgrade().deref()).clone())));
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new({
                        let mut __bytes = (args_2).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                ({ (*f.upgrade().deref()).clone() }).call(
                    __return.clone(),
                    ParameterObject::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(f: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>, args: RvalueRef<i32>) -> bool {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_11(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: LvalueRef<Point_1>,
) -> LvalueRef<i32> {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_0(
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
pub fn __invoke_12(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: RvalueRef<Ptr<Point_1>>,
) -> LvalueRef<i32> {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_deref_2(
                                LvalueRef::bind((f).clone()),
                                RvalueRef::bind((args).clone()),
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
impl std_function_int__int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_int__int__::make_17_class_std___cpp2rust_bind_int__ptr__int__int___int__struct_std___cpp2rust_placeholder_1___ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__int_>,
}
impl std_function_int__int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                args,
            )
        });
    }
    fn make_17_class_std___cpp2rust_bind_int__ptr__int__int___int__struct_std___cpp2rust_placeholder_1___(
        f: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__int__ {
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
pub struct std___cpp2rust_callable_base_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int__int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_int__int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(16)]
    f_: std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable = std___cpp2rust_callable_base_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(c"St19__cpp2rust_callableISt15__cpp2rust_bindIPFiiiEJiSt22__cpp2rust_placeholderILi1EEEEiJiEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>, __a0: i32 ,)  -> i32 { std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>>, )  -> Ptr< std___cpp2rust_callable_base_int__int_ > { std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_int__int_> for std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ {  fn upcast(__p: Ptr< std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ > ) -> Ptr< std___cpp2rust_callable_base_int__int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_> for std___cpp2rust_callable_base_int__int_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_int__int_ > ) -> Ptr< std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base))) } }
impl Polymorphic for std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); } pub fn call ( this: LvalueRef<Self> , args : i32 , ) -> i32 { let this = this.as_pointer(); let args : Value<i32 >  = Rc::new(RefCell::new(args)) ;
{ return ( { std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(field_ptr!(this , f_) ) , RvalueRef ::bind ( args .as_pointer() ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_int__int_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_13 ( Ptr::<i8 >::from_string_literal(b"St15__cpp2rust_bindIPFiiiEJiSt22__cpp2rust_placeholderILi1EEEE" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_int__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_int__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl
    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.const_cast();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_2_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__, __base))) } }
impl
    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((*first.upgrade().deref()));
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
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
                    __base
                ),
            )
        })
    }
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
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.const_cast();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_2_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_2(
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
        field!(this, element).write((first.read()));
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
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<Ptr<i32>>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr< std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ >,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    > {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr< std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ >,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    > {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ _a0.read().__base });
        field!(this, element).write({ (*_a0.upgrade().deref()).element.clone() });
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.const_cast();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_1_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, rest: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let first = first.as_pointer(); let rest = rest.const_cast(); std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, __base), tag , LvalueRef::bind((rest ).clone() )) ;
field!(this, element).write(((*first.upgrade().deref()) ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    #[offset(0)]
    #[byte_size(16)]
    pub element: std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__, __base))) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Vec<i8>>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    #[offset(0)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
        >,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
        >,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element)
            .write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
pub struct std___cpp2rust_indices_0__1_ {}
pub fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_19(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    >,
) -> LvalueRef<Ptr<i32>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_21(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_22(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_23(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>>,
) -> LvalueRef<Const<std___cpp2rust_placeholder_1_>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_24(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
    >,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.const_cast();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { #[offset(0)] #[byte_size(1)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ , }
impl std_tuple_std___cpp2rust_placeholder_2___int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.const_cast();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_std___cpp2rust_placeholder_2___int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__::constructor_2_2(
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
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    fn __assign_28_int_struct_std___cpp2rust_placeholder_1__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__std___cpp2rust_placeholder_1__>>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs =
                (({ __cpp2rust_element_24(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .const_cast()
                    .read());
            ({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            let __rhs = (*({
                __cpp2rust_element_23(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .const_cast()
            .upgrade()
            .deref());
            ({
                __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __assign_moved_29_int_struct_std___cpp2rust_placeholder_1__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            let __rhs = (*({
                __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .upgrade()
            .deref());
            ({
                __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
}
impl CopyAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__std___cpp2rust_placeholder_1__>>,
    ) -> LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_tuple_int__std___cpp2rust_placeholder_1__::__assign_28_int_struct_std___cpp2rust_placeholder_1__0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
    ) -> LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int__std___cpp2rust_placeholder_1__::__assign_moved_29_int_struct_std___cpp2rust_placeholder_1__0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<Ptr<i32>>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements:
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
}
impl std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
impl std_tuple_std___cpp2rust_placeholder_1___int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.const_cast();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_std___cpp2rust_placeholder_1___int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
}
impl std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub  fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let values_0 = values_0.as_pointer(); let values_1 = values_1.const_cast(); std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { #[offset(0)] #[byte_size(16)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ , }
impl std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Vec<i8>>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(32)]
pub struct std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __elements:
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
}
impl std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
pub fn get_25(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_14(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_26(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_27(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_16(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_28(t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_17(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_29(t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_30(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_31(
    t: LvalueRef<std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<Ptr<i32>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_19(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_32(
    t: LvalueRef<std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_33(
    t: LvalueRef<std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_20(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_34(
    t: LvalueRef<std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_35(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_21(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_36(t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_17(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_37(
    t: LvalueRef<std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_22(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_38(
    t: LvalueRef<std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_2_ {}
libcc2rs::shared_static!(
    pub static _1_39: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
libcc2rs::shared_static!(
    pub static _2_40: Value<std___cpp2rust_placeholder_2_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_2_>::default()));
);
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: FnPtr<fn(i32 ,i32 ,) -> i32 > , bound_2: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound_2 = bound_2.const_cast(); let bound_3 = bound_3.const_cast(); field!(this, f_).write((f ).clone() ); std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, bound_), LvalueRef::bind((bound_2 ).clone() ), LvalueRef::bind((bound_3 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32, i32) -> i32>,
    #[offset(8)]
    #[byte_size(1)]
    bound_: std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { pub fn operator_call_2_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::__call_4_0_1_int_int ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __call_4_0_1_int_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0__1_ , args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __invoke_3 ( LvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_int_int ( LvalueRef ::bind ( (( { get_25 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (( { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int_int ( LvalueRef ::bind ( (( { get_26 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: FnPtr<fn(i32, i32) -> i32>,
        bound_2: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        bound_3: RvalueRef<i32>,
    ) {
        let bound_2 = bound_2.const_cast();
        let bound_3 = bound_3.as_pointer();
        field!(this, f_).write((f).clone());
        std_tuple_std___cpp2rust_placeholder_2___int_::constructor_3_1(
            field_ptr!(this, bound_),
            LvalueRef::bind((bound_2).clone()),
            RvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    #[offset(0)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32, i32) -> i32>,
    #[offset(8)]
    #[byte_size(4)]
    bound_: std_tuple_std___cpp2rust_placeholder_2___int_,
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    pub fn operator_call_2_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return ({
            std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_::__call_4_0_1_int_int ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , )
        });
    }
    fn __call_4_0_1_int_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        return ({
            __invoke_4(
                LvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind(
                    ({
                        std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_int_int(
                            LvalueRef::bind(
                                ({ get_27(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args_1).clone()),
                            RvalueRef::bind((args_2).clone()),
                        )
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_int__void_::get_1_int_int(
                            LvalueRef::bind(
                                ({ get_28(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args_1).clone()),
                            RvalueRef::bind((args_2).clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
    }
}
impl
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
        bound_2: LvalueRef<i32>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = f.as_pointer();
        let bound_2 = bound_2.as_pointer();
        let bound_3 = bound_3.const_cast();
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        std_tuple_int__std___cpp2rust_placeholder_1__::constructor_3_1(
            field_ptr!(this, bound_),
            LvalueRef::bind((bound_2).clone()),
            LvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(8)]
pub struct std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn(LvalueRef<i32>, i32) -> i32>,
    #[offset(4)]
    #[byte_size(4)]
    bound_: std_tuple_int__std___cpp2rust_placeholder_1__,
}
impl
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    pub fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
    fn __call_4_0_1_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __invoke_5(
                LvalueRef::bind(field_ptr!(this, f_)),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_int__void_::get_1_int(
                            LvalueRef::bind(
                                ({ get_29(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind(
                    ({
                        std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int(
                            LvalueRef::bind(
                                ({ get_30(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > >, bound_2: RvalueRef<Ptr<i32> >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = f.as_pointer(); let bound_2 = bound_2.as_pointer(); let bound_3 = bound_3.const_cast(); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_3_1(field_ptr!(this, bound_), RvalueRef::bind((bound_2 ).clone() ), LvalueRef::bind((bound_3 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn(LvalueRef<i32>, i32) -> i32>,
    #[offset(8)]
    #[byte_size(8)]
    bound_: std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ { pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ >, ) { let _a0 = _a0.as_pointer(); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_5(field_ptr!(this, bound_), RvalueRef::bind(field_ptr!(_a0 , bound_) )) ;
} pub fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args = args.as_pointer(); return ( { std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __call_4_0_1_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0__1_ , args: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __invoke_6 ( LvalueRef ::bind ( field_ptr!(this , f_) ) , LvalueRef ::bind ( (( { std___cpp2rust_bound_std_reference_wrapper_int___void_::get_1_int ( LvalueRef ::bind ( (( { get_31 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (( { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int ( LvalueRef ::bind ( (( { get_32 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: FnPtr<fn(i32, i32) -> i32>,
        bound_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        bound_3: RvalueRef<i32>,
    ) {
        let bound_2 = bound_2.const_cast();
        let bound_3 = bound_3.as_pointer();
        field!(this, f_).write((f).clone());
        std_tuple_std___cpp2rust_placeholder_1___int_::constructor_3_1(
            field_ptr!(this, bound_),
            LvalueRef::bind((bound_2).clone()),
            RvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    #[offset(0)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32, i32) -> i32>,
    #[offset(8)]
    #[byte_size(4)]
    bound_: std_tuple_std___cpp2rust_placeholder_1___int_,
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    pub fn operator_call_2_int_ref(this: LvalueRef<Self>, args: LvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_::__call_4_0_1_int_ref ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , LvalueRef ::bind ( (args ).clone() ) , )
        });
    }
    fn __call_4_0_1_int_ref(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: LvalueRef<i32>,
    ) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __invoke_7(
                LvalueRef::bind(field_ptr!(this, f_)),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int_ref(
                            LvalueRef::bind(
                                ({ get_35(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            LvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_int__void_::get_1_int_ref(
                            LvalueRef::bind(
                                ({ get_36(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            LvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: FnPtr<fn(i32 ,i32 ,) -> i32 > , bound_2: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound_2 = bound_2.as_pointer(); let bound_3 = bound_3.const_cast(); field!(this, f_).write((f ).clone() ); std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::constructor_3_1(field_ptr!(this, bound_), RvalueRef::bind((bound_2 ).clone() ), LvalueRef::bind((bound_3 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { #[offset(0)] #[byte_size(8)] f_ : FnPtr<fn(i32 ,i32 ,) -> i32 > , #[offset(8)] #[byte_size(16)] bound_ : std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ , }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args = args.as_pointer(); return ( { std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __call_4_0_1_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0__1_ , args: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args = args.as_pointer(); return { temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_2 = Rc::new(RefCell::new(( { std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___void_::get_1_int ( LvalueRef ::bind ( (( { get_33 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ))); __invoke_3 ( LvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , RvalueRef ::bind ( (( { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int ( LvalueRef ::bind ( (( { get_34 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) , ) } ) } ;
} }
impl std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: FnPtr<fn(i32, i32) -> i32>,
        bound_2: RvalueRef<i32>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let bound_2 = bound_2.as_pointer();
        let bound_3 = bound_3.const_cast();
        field!(this, f_).write((f).clone());
        std_tuple_int__std___cpp2rust_placeholder_1__::constructor_3_2(
            field_ptr!(this, bound_),
            RvalueRef::bind((bound_2).clone()),
            LvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32, i32) -> i32>,
    #[offset(8)]
    #[byte_size(4)]
    bound_: std_tuple_int__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    pub fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
    fn __call_4_0_1_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __invoke_8(
                LvalueRef::bind(field_ptr!(this, f_)),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_int__void_::get_1_int(
                            LvalueRef::bind(
                                ({ get_29(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind(
                    ({
                        std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int(
                            LvalueRef::bind(
                                ({ get_30(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<Const<Vec<i8> >>,)> >, bound_2: LvalueRef<Vec<i8> >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = f.as_pointer(); let bound_2 = bound_2.as_pointer(); let bound_3 = bound_3.const_cast(); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_3_1(field_ptr!(this, bound_), LvalueRef::bind((bound_2 ).clone() ), LvalueRef::bind((bound_3 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(40)]
pub struct std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
    #[offset(8)]
    #[byte_size(32)]
    bound_: std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ { pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ >, ) { let _a0 = _a0.as_pointer(); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_5(field_ptr!(this, bound_), RvalueRef::bind(field_ptr!(_a0 , bound_) )) ;
} pub fn operator_call_2_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , args : Ptr< i8 > , ) { let this = this.as_pointer(); ( { std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__::__call_4_0_1_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , __return.clone() , <std___cpp2rust_indices_0__1_ >::default() , (args ).clone() , ) } ) ;
return ;
;
} fn __call_4_0_1_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , mut _a0 : std___cpp2rust_indices_0__1_ , args : Ptr< i8 > , ) { let this = this.as_pointer(); ( { __invoke_9 ( __return.clone() , LvalueRef ::bind ( field_ptr!(this , f_) ) , LvalueRef ::bind ( (( { std___cpp2rust_bound_std_basic_string_char___void_::get_1_const_char__ref_arr2arr ( LvalueRef ::bind ( (( { get_37 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , (args ).clone() , ) } ) ).as_pointer() ) , ( { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_const_char__ref_arr2arr ( LvalueRef ::bind ( (( { get_38 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , (args ).clone() , ) } ) , ) } ) ;
return ;
;
} }
pub fn __cpp2rust_nth_argument_41(arg: RvalueRef<i32>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_pointer();
    let args = args.as_pointer();
    {
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_42(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_nth_argument_42(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_pointer();
    {
        return RvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_nth_argument_43(arg: RvalueRef<i32>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_pointer();
    let args = args.as_pointer();
    {
        return RvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_nth_argument_44(arg: LvalueRef<i32>) -> LvalueRef<i32> {
    let arg = arg.as_pointer();
    {
        return LvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_nth_argument_45(arg: Ptr<i8>) -> Ptr<i8> {
    {
        return (arg).clone();
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_int__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    pub fn get_1_int_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        return RvalueRef::bind(
            ({
                __cpp2rust_nth_argument_41(
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_char__ref_arr2arr_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub fn get_1_int_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        return RvalueRef::bind(
            ({
                __cpp2rust_nth_argument_43(
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn get_1_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.const_cast();
        let args = args.as_pointer();
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_42(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
    pub fn get_1_int_ref(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let _a0 = _a0.const_cast();
        let args = args.as_pointer();
        return LvalueRef::bind(
            ({ __cpp2rust_nth_argument_44(LvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
    pub fn get_1_const_char__ref_arr2arr(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: Ptr<i8>,
    ) -> Ptr<i8> {
        let _a0 = _a0.const_cast();
        return ({ __cpp2rust_nth_argument_45((args).clone()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_int__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_int_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__void_ {}
impl std___cpp2rust_bound_int__void_ {
    pub fn get_1_int_int(
        bound: LvalueRef<i32>,
        _a1: RvalueRef<i32>,
        _a2: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let bound = bound.as_pointer();
        let _a1 = _a1.as_pointer();
        let _a2 = _a2.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
    pub fn get_1_int(bound: LvalueRef<i32>, _a1: RvalueRef<i32>) -> LvalueRef<i32> {
        let bound = bound.as_pointer();
        let _a1 = _a1.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
    pub fn get_1_int_ref(bound: LvalueRef<i32>, _a1: LvalueRef<i32>) -> LvalueRef<i32> {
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
pub struct std___cpp2rust_bound_std_reference_wrapper_int___result_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_reference_wrapper_int___void_ {}
impl std___cpp2rust_bound_std_reference_wrapper_int___void_ {
    pub fn get_1_int(bound: LvalueRef<Const<Ptr<i32>>>, _a1: RvalueRef<i32>) -> LvalueRef<i32> {
        let bound = bound.const_cast();
        let _a1 = _a1.as_pointer();
        return LvalueRef::bind(({ (*bound.upgrade().deref()).clone() }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___result_int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___void_
{}
impl std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___void_ { pub fn get_1_int ( bound: LvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, args: RvalueRef<i32 >, ) -> i32 { let bound = bound.as_pointer(); let args = args.as_pointer(); return ( { std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ :: operator_call_2_int_ref ( LvalueRef::bind((bound ).clone()) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_basic_string_char___result_const_char__ref_arr2arr_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_basic_string_char___void_ {}
impl std___cpp2rust_bound_std_basic_string_char___void_ {
    pub fn get_1_const_char__ref_arr2arr(
        bound: LvalueRef<Vec<i8>>,
        _a1: Ptr<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let bound = bound.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {}
impl
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ { }pub fn bind_46 ( f : FnPtr<fn(i32 ,i32 ,) -> i32 > , args_1: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , (f ).clone() , LvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_47(
    f: FnPtr<fn(i32, i32) -> i32>,
    args_1: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    return {
        let __v: Value<
            std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , (f ).clone() , LvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_48(
    f: RvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), LvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn bind_49 ( f: RvalueRef<FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > >, args_1: RvalueRef<Ptr<i32> >, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__{
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_50(
    f: FnPtr<fn(i32, i32) -> i32>,
    args_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    return {
        let __v: Value<
            std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , (f ).clone() , LvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn bind_51 ( f : FnPtr<fn(i32 ,i32 ,) -> i32 > , args_1: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__{
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , (f ).clone() , RvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_52(
    f: FnPtr<fn(i32, i32) -> i32>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<
            std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , (f ).clone() , RvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_53(
    __return: Ptr< std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ >,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>>,
    args_1: LvalueRef<Vec<i8>>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_1_1(__return.clone(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), LvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_mem_fn_int_Point_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    member_: DataMemberPointer,
}
impl std___cpp2rust_mem_fn_int_Point_ptr_ {
    pub fn constructor_1(this: Ptr<Self>, mut member: DataMemberPointer) {
        field!(this, member_).write(member);
    }
    pub fn operator_call_2_struct_Point_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Point_1>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let args = args.as_pointer();
        return LvalueRef::bind(
            ({
                __invoke_11(
                    LvalueRef::bind(field_ptr!(this, member_)),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_call_2_struct_Point_ptr(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<Ptr<Point_1>>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let args = args.as_pointer();
        return LvalueRef::bind(
            ({
                __invoke_12(
                    LvalueRef::bind(field_ptr!(this, member_)),
                    RvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
pub fn mem_fn_54(mut member: DataMemberPointer) -> std___cpp2rust_mem_fn_int_Point_ptr_ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_int_Point_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_int_Point_ptr_::constructor_1(__v.as_pointer(), member);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
impl std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: LvalueRef<FnPtr<fn(i32) -> bool>>,
    ) {
        let f = f.as_pointer();
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32) -> bool>,
}
impl std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    pub fn operator_call_2_int(this: LvalueRef<Const<Self>>, args: RvalueRef<i32>) -> bool {
        let this = this.const_cast();
        let args = args.as_pointer();
        return !({
            __invoke_10(
                LvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
}
pub fn not_fn_55(
    f: LvalueRef<FnPtr<fn(i32) -> bool>>,
) -> std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    let f = f.as_pointer();
    return {
        let __v: Value<std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((f).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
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
pub fn subtract_56(mut a: i32, mut b: i32) -> i32 {
    return (a - b);
}
pub fn bind_57() {
    let swapped : Value<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(( { bind_46 ( FnPtr::<fn(i32 ,i32 ,) -> i32 >::new(subtract_56) , LvalueRef ::bind ( _2_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( _1_39.with(|v| v.as_pointer()) ) , ) } ) )) ;
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_3 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_4 = Rc::new(RefCell::new(10)));
                std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ :: operator_call_2_int_int ( LvalueRef::bind(swapped .as_pointer() ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , )
            }) == 9)
        )
    };
    let minus_one: Value<
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_,
    > = Rc::new(RefCell::new({
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_5 = Rc::new(RefCell::new(1)));
            bind_47(
                FnPtr::<fn(i32, i32) -> i32>::new(subtract_56),
                LvalueRef::bind(_2_40.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    }));
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_6 = Rc::new(RefCell::new(100)));
                temporary!(__tmp_7 = Rc::new(RefCell::new(7)));
                std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ :: operator_call_2_int_int ( LvalueRef::bind(minus_one .as_pointer() ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , )
            }) == 6)
        )
    };
    let total: Value<i32> = Rc::new(RefCell::new(5));
    let copy : Value<std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new({ temporary!(__tmp_8: Value<FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_8 = Rc::new(RefCell::new(FnPtr::<fn(LvalueRef<i32 >,i32 ,) -> i32 >::new ( | n: LvalueRef<i32 >, mut a : i32 , | -> i32 { { let n = n.as_pointer(); return { { n.with_mut(|__v| *__v = *__v + a ) } ;
(n.read()) } ;
} } ) ))); bind_48 ( RvalueRef ::bind ( __tmp_8.as_pointer() ) , LvalueRef ::bind ( total .as_pointer() ) , LvalueRef ::bind ( _1_39.with(|v| v.as_pointer()) ) , ) } ) } )) ;
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_9 = Rc::new(RefCell::new(1)));
                std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(copy .as_pointer() ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , )
            }) == 6)
                && (({
                    temporary!(__tmp_10 = Rc::new(RefCell::new(1)));
                    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(copy .as_pointer() ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , )
                }) == 7)
                && ((*total.borrow()) == 5))
        )
    };
    let add : Value<std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new({ temporary!(__tmp_11: Value<FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<Ptr<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_11 = Rc::new(RefCell::new(FnPtr::<fn(LvalueRef<i32 >,i32 ,) -> i32 >::new ( | n: LvalueRef<i32 >, mut a : i32 , | -> i32 { { let n = n.as_pointer(); return { { n.with_mut(|__v| *__v = *__v + a ) } ;
(n.read()) } ;
} } ) ))); temporary!(__tmp_12 = Rc::new(RefCell::new(( { ref_58 ( LvalueRef ::bind ( total .as_pointer() ) , ) } ) ))); bind_49 ( RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , LvalueRef ::bind ( _1_39.with(|v| v.as_pointer()) ) , ) } ) } )) ;
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_13 = Rc::new(RefCell::new(3)));
                std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(add .as_pointer() ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , )
            }) == 8)
                && ((*total.borrow()) == 8))
        )
    };
    let nested : Value<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new({ temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_14: Value<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_14 = Rc::new(RefCell::new(( { temporary!(__tmp_15 = Rc::new(RefCell::new(1 ))); bind_50 ( FnPtr::<fn(i32 ,i32 ,) -> i32 >::new(subtract_56) , LvalueRef ::bind ( _1_39.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) ))); bind_51 ( FnPtr::<fn(i32 ,i32 ,) -> i32 >::new(subtract_56) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , LvalueRef ::bind ( _1_39.with(|v| v.as_pointer()) ) , ) } ) } )) ;
    {
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_16 = Rc::new(RefCell::new(10)));
                std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(nested .as_pointer() ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , )
            }) == -1_i32)
        )
    };
    object!(function, (std_function_int__int__), |function| {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__int__::constructor_5_1(
            function.clone(),
            RvalueRef::bind(temporary!(
                __tmp_17 = Rc::new(RefCell::new(
                    ({
                        temporary!(__tmp_18 = Rc::new(RefCell::new(50)));
                        bind_52(
                            FnPtr::<fn(i32, i32) -> i32>::new(subtract_56),
                            RvalueRef::bind(__tmp_18.as_pointer()),
                            LvalueRef::bind(_1_39.with(|v| v.as_pointer())),
                        )
                    })
                ))
            )),
        )
    });
    assert!(
        (({ std_function_int__int__::operator_call(LvalueRef::bind(function.as_pointer()), 8,) })
            == 42)
    );
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    object!(append, (std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ ), |append| { temporary!(__tmp_19: Value<FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_19 = Rc::new(RefCell::new(FnPtr::<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<Const<Vec<i8> >>,)>::new ( | __return: Ptr< Vec<i8> > , s : ParameterObject<Vec<i8> > , t: LvalueRef<Const<Vec<i8> >>, | { { let s = s.as_pointer(); let t = t.const_cast(); __return .write ( {let mut __s = ({ ((*s.upgrade().deref()) ).clone() }); __s.append_chars(((*t.upgrade().deref()) ).chars()); __s} ) ;
return ;
;
} } ) ))); bind_53 ( append.clone() , RvalueRef ::bind ( __tmp_19.as_pointer() ) , LvalueRef ::bind ( text .as_pointer() ) , LvalueRef ::bind ( _1_39.with(|v| v.as_pointer()) ) , ) } )  });
    {
        temporary!(__tmp_21: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( match (temporary!(__tmp_21, std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ :: operator_call_2_const_char__ref_arr2arr ( LvalueRef::bind(append .as_pointer() ) , __tmp_21.as_pointer() , Ptr::<i8 >::from_string_literal(b"b" ) , ) ),) { (__tmp_20,) => { (Ptr::<i8 >::from_string_literal(b"ab" ) ).with_c_str(|__s| ((*__tmp_20.upgrade().deref()) )[..((*__tmp_20.upgrade().deref()) ).len().saturating_sub(1)] == *__s) } } ) && ( (Ptr::<i8 >::from_string_literal(b"a" ) ).with_c_str(|__s| ((*text.borrow()) )[..((*text.borrow()) ).len().saturating_sub(1)] == *__s) ) ))
    };
}
pub fn not_fn_59() {
    let even: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> bool>::new(
        |mut n: i32| -> bool {
            {
                return ((n % 2) == 0);
            }
        },
    )));
    let odd: Value<std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__> = Rc::new(
        RefCell::new(({ not_fn_55(LvalueRef::bind(even.as_pointer())) })),
    );
    {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_22 = Rc::new(RefCell::new(3)));
                std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__::operator_call_2_int(
                    LvalueRef::bind(odd.as_pointer()),
                    RvalueRef::bind(__tmp_22.as_pointer()),
                )
            }) && (!({
                temporary!(__tmp_23 = Rc::new(RefCell::new(4)));
                std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__::operator_call_2_int(
                    LvalueRef::bind(odd.as_pointer()),
                    RvalueRef::bind(__tmp_23.as_pointer()),
                )
            })))
        )
    };
}
pub fn mem_fn_60() {
    let p: Value<Point_1> = Rc::new(RefCell::new(Point_1 { x: 3 }));
    let x: Value<std___cpp2rust_mem_fn_int_Point_ptr_> = Rc::new(RefCell::new(
        ({
            mem_fn_54(DataMemberPointer::from_offset(
                offset_of_field!(Point_1, x) as isize
            ))
        }),
    ));
    ({
        std___cpp2rust_mem_fn_int_Point_ptr_::operator_call_2_struct_Point_ref(
            LvalueRef::bind(x.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
        )
    })
    .as_pointer()
    .write(4);
    {
        temporary!(__tmp_24: Value<Ptr< Point_1 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({ (*p.borrow()).x } == 4)
                && ((({
                    temporary!(__tmp_24 = Rc::new(RefCell::new((p.as_pointer()))));
                    std___cpp2rust_mem_fn_int_Point_ptr_::operator_call_2_struct_Point_ptr(
                        LvalueRef::bind(x.as_pointer()),
                        RvalueRef::bind(__tmp_24.as_pointer()),
                    )
                })
                .as_pointer()
                .read())
                    == 4))
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Point_1 {
    #[offset(0)]
    pub x: i32,
}
pub fn exchange_61() {
    let n: Value<i32> = Rc::new(RefCell::new(1));
    {
        temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_25 = Rc::new(RefCell::new(2)));
                exchange_62(
                    LvalueRef::bind(n.as_pointer()),
                    RvalueRef::bind(__tmp_25.as_pointer()),
                )
            }) == 1)
                && ((*n.borrow()) == 2))
        )
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"old")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(old, (Vec<i8>), |old| ({
        exchange_63(
            old.clone(),
            LvalueRef::bind(s.as_pointer()),
            Ptr::<i8>::from_string_literal(b"new"),
        )
    }));
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"old")).with_c_str(|__s| {
                (*old.borrow())[..(*old.borrow()).len().saturating_sub(1)] == *__s
            })) && ((Ptr::<i8>::from_string_literal(b"new"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s))
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ bind_57() });
    ({ not_fn_59() });
    ({ mem_fn_60() });
    ({ exchange_61() });
    return 0;
}
pub fn ref_58(object: LvalueRef<i32>) -> Ptr<i32> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn exchange_62(object: LvalueRef<i32>, value: RvalueRef<i32>) -> i32 {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: i32 = (object.read());
    object.write((value.read()));
    return old;
}
pub fn exchange_63(__return: Ptr<Vec<i8>>, object: LvalueRef<Vec<i8>>, value: Ptr<i8>) {
    let object = object.as_pointer();
    let old: Value<Vec<i8>> = Rc::new(RefCell::new(
        object.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
    ));
    let _dtor_old = DestroyGuard::new(&old);
    {
        let mut __tmp_26 = { (value).clone() };
        let __s = (__tmp_26).to_c_bytes();
        object.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    __return.write((*old.borrow_mut()).take_chars());
    return;
}
pub fn type_info_of_13(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_64> = (*first_65.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_64 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_65.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_65.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_65.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_64 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_64>,
}
libcc2rs::shared_static!(
    static first_65: Value<Ptr<Node_64>> = Rc::new(RefCell::new(Ptr::<Node_64>::null()));
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_int__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::move_assign is never defined") } }
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1___int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1___int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1___int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1___int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_2___int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_2___int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_2___int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_2___int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = _1_39.with(|_| ());
    let _ = _2_40.with(|_| ());
}
