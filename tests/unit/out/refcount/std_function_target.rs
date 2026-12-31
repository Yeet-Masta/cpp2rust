extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memobj_ref_0(
    f: LvalueRef<DataMemberPointer>,
    object: LvalueRef<Const<Add>>,
) -> LvalueRef<Const<i32>> {
    let f = f.as_pointer();
    let object = object.const_cast();
    return LvalueRef::bind((object).member::<i32>((f.read())));
}
pub fn __invoke_1(f: LvalueRef<std_function_int__int__>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            std_function_int__int__::operator_call(LvalueRef::bind((f).clone()), (args.read()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<Const<Add>>,
) -> LvalueRef<Const<i32>> {
    let f = f.as_pointer();
    let args = args.const_cast();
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
                        .const_cast(),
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
    pub fn constructor_5_1(this: Ptr<Self>, f: FnPtr<fn(i32) -> i32>) {
        field!(this, callable_)
            .write(({ std_function_int__int__::make_17_int__ref__int_((f).clone()) }));
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_2(this: Ptr<Self>, f: RvalueRef<Add>) {
        let f = f.as_pointer();
        field!(this, callable_)
            .write(({ std_function_int__int__::make_17_struct_Add(RvalueRef::bind((f).clone())) }));
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_3(this: Ptr<Self>, f: RvalueRef<Ptr<std_function_int__int__>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_int__int__::make_17_class_std_reference_wrapper_class_std_function_int__int____ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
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
    pub fn target_type(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(if (this.with(|__s| __s.callable_.clone())).is_null() {
            (({ type_info_of_3(Ptr::<i8>::from_string_literal(b"v")) }).const_cast())
        } else {
            (({
                std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
                    this.with(|__s| __s.callable_.clone()),
                ))
            })
            .const_cast())
        });
    }
    pub fn operator_assign_10_class__lambda_at_std_function_target_cpp_24_12__ref_0(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> LvalueRef<std_function_int__int__> {
        let this = this.as_pointer();
        let f = f.as_pointer();
        let mut callable: Ptr<std___cpp2rust_callable_base_int__int_> = ({
            std_function_int__int__::make_17_class__lambda_at_std_function_target_cpp_24_12__ref(
                LvalueRef::bind((f).clone()),
            )
        });
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, callable_).write((callable).clone());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_10_int__ref__int__0(
        this: LvalueRef<Self>,
        f: FnPtr<fn(i32) -> i32>,
    ) -> LvalueRef<std_function_int__int__> {
        let this = this.as_pointer();
        let mut callable: Ptr<std___cpp2rust_callable_base_int__int_> =
            ({ std_function_int__int__::make_17_int__ref__int_((f).clone()) });
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, callable_).write((callable).clone());
        return LvalueRef::bind((this).clone());
    }
    pub fn target_15_int__ptr__int_(this: LvalueRef<Self>) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        {
            let mut found: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_> = {
                let __p = this.with(|__s| __s.callable_.clone());
                if __p.is_null() {
                    Ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>::null()
                } else {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__cast;
                    __f(
                        __p.clone(),
                        ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        ),
                    )
                    .map_or(
                        Ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>::null(),
                        |__r| *__r.downcast().unwrap(),
                    )
                }
            };
            if !(found).is_null() {
                return ({
                    std___cpp2rust_callable_int__ptr__int___int__int_::object(LvalueRef::bind(
                        found,
                    ))
                });
            }
        }
        return Ptr::<FnPtr<fn(i32) -> i32>>::null();
    }
    pub fn target_15_struct_Add(this: LvalueRef<Self>) -> Ptr<Add> {
        let this = this.as_pointer();
        {
            let mut found: Ptr<std___cpp2rust_callable_Add__int__int_> = {
                let __p = this.with(|__s| __s.callable_.clone());
                if __p.is_null() {
                    Ptr::<std___cpp2rust_callable_Add__int__int_>::null()
                } else {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__cast;
                    __f(
                        __p.clone(),
                        ::std::any::TypeId::of::<std___cpp2rust_callable_Add__int__int_>(),
                    )
                    .map_or(
                        Ptr::<std___cpp2rust_callable_Add__int__int_>::null(),
                        |__r| *__r.downcast().unwrap(),
                    )
                }
            };
            if !(found).is_null() {
                return ({
                    std___cpp2rust_callable_Add__int__int_::object(LvalueRef::bind(found))
                });
            }
        }
        return Ptr::<Add>::null();
    }
    pub fn target_15_class__lambda_at_std_function_target_cpp_24_12_(
        this: LvalueRef<Self>,
    ) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        {
            let mut found: Ptr<
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
            > = {
                let __p = this.with(|__s| __s.callable_.clone());
                if __p.is_null() {
                    Ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>::null()
                } else {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__cast;
                    __f(__p.clone(), ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>()).map_or(Ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>::null(), |__r| *__r.downcast().unwrap())
                }
            };
            if !(found).is_null() {
                return ({
                    std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::object ( LvalueRef::bind(found ) , )
                });
            }
        }
        return Ptr::<FnPtr<fn(i32) -> i32>>::null();
    }
    fn make_17_int__ref__int_(
        f: FnPtr<fn(i32) -> i32>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__int___int__int_  as ZeroInitialization>::zero_init()); { temporary!(__tmp_0: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_callable_int__ptr__int___int__int_::constructor_2(__p.clone(), RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new((f ).clone()))) )) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_struct_Add(f: RvalueRef<Add>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_Add__int__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_Add__int__int_::constructor_2(
                __p.clone(),
                RvalueRef::bind((f).clone()),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    fn make_17_class__lambda_at_std_function_target_cpp_24_12__ref(
        f: LvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::constructor_1(__p.clone(), LvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class_std_reference_wrapper_class_std_function_int__int____(
        f: RvalueRef<Ptr<std_function_int__int__>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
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
impl Default for std_function_int__int__ {
    fn default() -> Self {
        {
            std_function_int__int__ {
                callable_: Ptr::<std___cpp2rust_callable_base_int__int_>::null(),
            }
        }
    }
}
impl std_function_int__const_Add_ref__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<DataMemberPointer>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_int__const_Add_ref__::make_17_int_Add_ptr(RvalueRef::bind((f).clone()))
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__const_Add_ref__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>,
}
impl std_function_int__const_Add_ref__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, args: LvalueRef<Const<Add>>) -> i32 {
        let this = this.const_cast();
        let args = args.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_int__const_Add_ref_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    pub fn target_type(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(if (this.with(|__s| __s.callable_.clone())).is_null() {
            (({ type_info_of_3(Ptr::<i8>::from_string_literal(b"v")) }).const_cast())
        } else {
            (({
                std___cpp2rust_callable_base_int__const_Add_ref_::type__virtual(LvalueRef::bind(
                    this.with(|__s| __s.callable_.clone()),
                ))
            })
            .const_cast())
        });
    }
    fn make_17_int_Add_ptr(
        f: RvalueRef<DataMemberPointer>,
    ) -> Ptr<std___cpp2rust_callable_base_int__const_Add_ref_> {
        let f = f.as_pointer();
        {
            if (f.read()).is_null() {
                return Ptr::<std___cpp2rust_callable_base_int__const_Add_ref_>::null();
            }
        }
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__const_Add_ref__ {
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int__const_Add_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__const_Add_ref__VTable>,
}
pub struct std___cpp2rust_callable_base_int__const_Add_ref__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>),
    pub call: fn(
        LvalueRef<std___cpp2rust_callable_base_int__const_Add_ref_>,
        LvalueRef<Const<Add>>,
    ) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__const_Add_ref__VTable =
        std___cpp2rust_callable_base_int__const_Add_ref__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__const_Add_ref_>(
                c"St24__cpp2rust_callable_baseIiJRK3AddEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__const_Add_ref_>()
                {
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
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__const_Add_ref_>,
        __a0: LvalueRef<Const<Add>>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__const_Add_ref_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int__const_Add_ref_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>,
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
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__const_Add_ref_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_Add_ref_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_Add_ref_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__const_Add_ref_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_Add_ref_::__VTABLE_0,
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
#[byte_size(16)]
pub struct std___cpp2rust_callable_int__ptr__int___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                c"St19__cpp2rust_callableIPFiiEiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr__int___int__int_>()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_int__ptr__int___int__int_::call(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                                offset_of_field!(
                                    std___cpp2rust_callable_int__ptr__int___int__int_,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                )
            },
            clone: |__this| {
                std___cpp2rust_callable_int__ptr__int___int__int_::clone(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_int__ptr__int___int__int_::type_(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable_int__ptr__int___int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_int__ptr__int___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable_int__ptr__int___int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(offset_of_field!(
                std___cpp2rust_callable_int__ptr__int___int__int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_>,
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
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ this.with(|__s| __s.f_.clone()).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__int___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__ptr__int___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"PFiiE")) }).const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        return (field_ptr!(this, f_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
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
#[byte_size(16)]
pub struct std___cpp2rust_callable_Add__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(4)]
    f_: Add,
}
impl std___cpp2rust_callable_Add__int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_Add__int__int_>(
                c"St19__cpp2rust_callableI3AddiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_Add__int__int_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_Add__int__int_::call(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                                offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                            ),
                    ),
                    __a0,
                )
            },
            clone: |__this| {
                std___cpp2rust_callable_Add__int__int_::clone(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                        offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                    ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_Add__int__int_::type_(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                        offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                    ),
                ))
            },
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_Add__int__int_>, __a0: i32) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_> for std___cpp2rust_callable_Add__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_Add__int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_Add__int__int_> for std___cpp2rust_callable_base_int__int_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable_Add__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_Add__int__int_>(offset_of_field!(
                std___cpp2rust_callable_Add__int__int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_Add__int__int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_Add__int__int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_Add__int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_Add__int__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<Add>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<Add>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()));
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ Add::operator_call(LvalueRef::bind(field_ptr!(this, f_)), args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_Add__int__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_Add__int__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind(field_ptr!(this, f_)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"3Add")) }).const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<Add> {
        let this = this.as_pointer();
        return (field_ptr!(this, f_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable_Add__int__int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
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
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"Z4mainE3$_0")) }).const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        return (field_ptr!(this, f_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: Ptr<std_function_int__int__>,
}
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >(
                c"St19__cpp2rust_callableISt17reference_wrapperISt8functionIFiiEEEiJiEE"
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>,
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
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<Ptr<std_function_int__int__>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<Ptr<std_function_int__int__>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).clone());
    }
    pub fn call(this: LvalueRef<Self>, args: i32) -> i32 {
        let this = this.as_pointer();
        let args: Value<i32> = Rc::new(RefCell::new(args));
        {
            return ({
                reference_wrapper_operator_Call_4(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    RvalueRef::bind(args.as_pointer()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_3(Ptr::<i8>::from_string_literal(
                    b"St17reference_wrapperISt8functionIFiiEEE",
                ))
            })
            .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__const_Add_ref_,
    #[offset(8)]
    #[byte_size(8)]
    f_: DataMemberPointer,
}
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__const_Add_ref__VTable =
        std___cpp2rust_callable_base_int__const_Add_ref__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                c"St19__cpp2rust_callableIM3AddiiJRKS0_EE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                        offset_of_field!(
                            std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__const_Add_ref_>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                        offset_of_field!(
                            std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                        offset_of_field!(
                            std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(offset_of_field!(std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::clone(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                                __base
                            ),
                        ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::type_(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>,
        __a0: LvalueRef<Const<Add>>,
    ) -> i32 {
        std___cpp2rust_callable_base_int__const_Add_ref_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__const_Add_ref_> {
        std___cpp2rust_callable_base_int__const_Add_ref_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__const_Add_ref_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__const_Add_ref_>
    for std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__const_Add_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>
    for std___cpp2rust_callable_base_int__const_Add_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__const_Add_ref_>,
    ) -> Ptr<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                offset_of_field!(
                    std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>,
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
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<DataMemberPointer>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<DataMemberPointer>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn call(this: LvalueRef<Self>, args: LvalueRef<Const<Add>>) -> i32 {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            return (({
                __invoke_2(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    LvalueRef::bind((args).clone()),
                )
            })
            .const_cast()
            .read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__const_Add_ref_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"M3Addi")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_ });
    }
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
pub fn inc_5(mut x: i32) -> i32 {
    return (x + 1);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Add {
    #[offset(0)]
    pub n: i32,
}
impl Add {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return (x + this.with(|__s| __s.n));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        g,
        std_function_int__int__::constructor_5_1(FnPtr::<fn(i32) -> i32>::new(inc_5))
    );
    object!(h, (std_function_int__int__), |h| {
        temporary!(__tmp_1: Value<Add > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__int__::constructor_5_2(
            h.clone(),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(Add { n: 5 })))),
        )
    });
    let e: Value<std_function_int__int__> =
        Rc::new(RefCell::new(<std_function_int__int__>::default()));
    let _dtor_e = DestroyGuard::new(&e);
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_5 = {
                            ({
                                std_type_info::operator_eq(
                                    LvalueRef::bind(
                                        ({
                                            std_function_int__int__::target_type(LvalueRef::bind(
                                                g.as_pointer(),
                                            ))
                                        })
                                        .const_cast(),
                                    ),
                                    LvalueRef::bind(
                                        ({
                                            type_info_of_3(Ptr::<i8>::from_string_literal(b"PFiiE"))
                                        })
                                        .const_cast(),
                                    ),
                                )
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std_type_info::operator_eq(
                                LvalueRef::bind(
                                    ({
                                        std_function_int__int__::target_type(LvalueRef::bind(
                                            h.as_pointer(),
                                        ))
                                    })
                                    .const_cast(),
                                ),
                                LvalueRef::bind(
                                    ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"3Add")) })
                                        .const_cast(),
                                ),
                            )
                        })
                    },
                ) {
                    (__tmp_4, mut __tmp_6) => {
                        __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                        (__tmp_4).clone()
                    }
                },
                {
                    ({
                        std_type_info::operator_eq(
                            LvalueRef::bind(
                                ({
                                    std_function_int__int__::target_type(LvalueRef::bind(
                                        e.as_pointer(),
                                    ))
                                })
                                .const_cast(),
                            ),
                            LvalueRef::bind(
                                ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"v")) })
                                    .const_cast(),
                            ),
                        )
                    })
                },
            ) {
                (__tmp_3, mut __tmp_7) => {
                    __tmp_3.with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                    (__tmp_3).clone()
                }
            },
            {
                ({
                    std_type_info::operator_eq(
                        LvalueRef::bind(
                            ({
                                std_function_int__int__::target_type(LvalueRef::bind(
                                    h.as_pointer(),
                                ))
                            })
                            .const_cast(),
                        ),
                        LvalueRef::bind(
                            ({
                                std_function_int__int__::target_type(LvalueRef::bind(
                                    g.as_pointer(),
                                ))
                            })
                            .const_cast(),
                        ),
                    )
                })
            },
        ) {
            (__tmp_2, mut __tmp_8) => {
                __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_12 = {
                            ({
                                (({
                                    std_function_int__int__::target_15_int__ptr__int_(
                                        LvalueRef::bind(g.as_pointer()),
                                    )
                                })
                                .read())
                                .call(2)
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_12)));
                        libcc2rs::cout()
                    },
                    {
                        ((({
                            std_function_int__int__::target_15_int__ptr__int_(LvalueRef::bind(
                                g.as_pointer(),
                            ))
                        })
                        .read())
                            == FnPtr::<fn(i32) -> i32>::new(inc_5))
                    },
                ) {
                    (__tmp_11, mut __tmp_13) => {
                        __tmp_11.with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
                        (__tmp_11).clone()
                    }
                },
                {
                    (({
                        std_function_int__int__::target_15_struct_Add(LvalueRef::bind(
                            g.as_pointer(),
                        ))
                    })
                    .is_null())
                },
            ) {
                (__tmp_10, mut __tmp_14) => {
                    __tmp_10.with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
                    (__tmp_10).clone()
                }
            },
            {
                ({ std_function_int__int__::target_15_struct_Add(LvalueRef::bind(h.as_pointer())) })
                    .with(|__s| __s.n)
            },
        ) {
            (__tmp_9, mut __tmp_15) => {
                __tmp_9.with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    field!(
        ({ std_function_int__int__::target_15_struct_Add(LvalueRef::bind(h.as_pointer()),) }),
        n
    )
    .write(7);
    {
        {
            let mut __tmp_16 = {
                ({ std_function_int__int__::operator_call(LvalueRef::bind(h.as_pointer()), 1) })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let l: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return (x * 3);
            }
        },
    )));
    std_function_int__int__ :: operator_assign_10_class__lambda_at_std_function_target_cpp_24_12__ref_0 ( LvalueRef::bind(g .as_pointer() ) , LvalueRef ::bind ( l .as_pointer() ) , ) ;
    {
        match (
            {
                let mut __tmp_18 = {
                    ({
                        std_type_info::operator_eq(
                            LvalueRef::bind(
                                ({
                                    std_function_int__int__::target_type(LvalueRef::bind(
                                        g.as_pointer(),
                                    ))
                                })
                                .const_cast(),
                            ),
                            LvalueRef::bind(
                                ({
                                    type_info_of_3(Ptr::<i8>::from_string_literal(b"Z4mainE3$_0"))
                                })
                                .const_cast(),
                            ),
                        )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
                libcc2rs::cout()
            },
            {
                ( ! ( ( ( { std_function_int__int__::target_15_class__lambda_at_std_function_target_cpp_24_12_ ( LvalueRef::bind(g .as_pointer() ) , ) } ) ).is_null() ) )
            },
        ) {
            (__tmp_17, mut __tmp_19) => {
                __tmp_17.with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(r, (std_function_int__int__), |r| {
        temporary!(__tmp_20: Value<Ptr<std_function_int__int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__int__::constructor_5_3(
            r.clone(),
            RvalueRef::bind(temporary!(
                __tmp_20 = Rc::new(RefCell::new(({ ref_6(LvalueRef::bind(h.as_pointer()),) })))
            )),
        )
    });
    std_function_int__int__::operator_assign_10_int__ref__int__0(
        LvalueRef::bind(h.as_pointer()),
        FnPtr::<fn(i32) -> i32>::new(inc_5),
    );
    {
        {
            let mut __tmp_21 = {
                ({ std_function_int__int__::operator_call(LvalueRef::bind(r.as_pointer()), 1) })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_21)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(m, (std_function_int__const_Add_ref__), |m| {
        temporary!(__tmp_22: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__const_Add_ref__::constructor_5_1(
            m.clone(),
            RvalueRef::bind(temporary!(
                __tmp_22 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                    offset_of_field!(Add, n) as isize
                )))
            )),
        )
    });
    {
        temporary!(__tmp_25: Value<Add > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_24 = {
                        ({
                            temporary!(__tmp_25 = Rc::new(RefCell::new(Add { n: 4 })));
                            std_function_int__const_Add_ref__::operator_call(
                                LvalueRef::bind(m.as_pointer()),
                                LvalueRef::bind(__tmp_25.as_pointer()),
                            )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_24)));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_type_info::operator_eq(
                            LvalueRef::bind(
                                ({
                                    std_function_int__const_Add_ref__::target_type(LvalueRef::bind(
                                        m.as_pointer(),
                                    ))
                                })
                                .const_cast(),
                            ),
                            LvalueRef::bind(
                                ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"M3Addi")) })
                                    .const_cast(),
                            ),
                        )
                    })
                },
            ) {
                (__tmp_23, mut __tmp_26) => {
                    __tmp_23.with_mut(|__v: &mut Stream| __v.put((__tmp_26)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn ref_6(object: LvalueRef<std_function_int__int__>) -> Ptr<std_function_int__int__> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn reference_wrapper_operator_Call_4(
    wrapper: LvalueRef<Const<Ptr<std_function_int__int__>>>,
    args: RvalueRef<i32>,
) -> i32 {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_1(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn type_info_of_3(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_7> = (*first_8.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_7 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_8.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_8.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_8.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_7 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_7>,
}
libcc2rs::shared_static!(
    static first_8: Value<Ptr<Node_7>> = Rc::new(RefCell::new(Ptr::<Node_7>::null()));
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_int__const_Add_ref__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__const_Add_ref__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__const_Add_ref__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__const_Add_ref__::move_assign is never defined")
    }
}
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
pub fn __cpp2rust_init_globals() {}
