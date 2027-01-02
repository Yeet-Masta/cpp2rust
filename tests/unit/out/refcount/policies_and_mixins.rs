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
    object: LvalueRef<Person>,
) -> LvalueRef<i32> {
    let f = f.const_cast();
    let object = object.as_pointer();
    return LvalueRef::bind((object).member::<i32>(f.read()));
}
pub fn __invoke_1(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<Field_Person__std_basic_string_char__>>,
    args_2: LvalueRef<Const<Field_Person__int_>>,
    args_3: LvalueRef<Const<Field_Person__double_>>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<Field_Person__std_basic_string_char__>>,
                    LvalueRef<Const<Field_Person__int_>>,
                    LvalueRef<Const<Field_Person__double_>>,
                )>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                    LvalueRef::bind((args_3).clone()),
                )
        };
        return;
    }
}
pub fn __invoke_2(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: LvalueRef<Person>,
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
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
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
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
impl std_function_int__Person_ref__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_mem_fn_int_Person_ptr_>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int__Person_ref__::make_17_class_std___cpp2rust_mem_fn_int_Person_ptr_(
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__Person_ref__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__Person_ref_>,
}
impl std_function_int__Person_ref__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, args: LvalueRef<Person>) -> i32 {
        let this = this.const_cast();
        let args = args.as_pointer();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_int__Person_ref_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn make_17_class_std___cpp2rust_mem_fn_int_Person_ptr_(
        f: RvalueRef<std___cpp2rust_mem_fn_int_Person_ptr_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Person_ref_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__Person_ref__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, callable_).cloned();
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
pub struct std___cpp2rust_callable_base_int__Person_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__Person_ref__VTable>,
}
pub struct std___cpp2rust_callable_base_int__Person_ref__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__Person_ref_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__Person_ref_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__Person_ref_>),
    pub call:
        fn(LvalueRef<std___cpp2rust_callable_base_int__Person_ref_>, LvalueRef<Person>) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Person_ref_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Person_ref__VTable =
        std___cpp2rust_callable_base_int__Person_ref__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__Person_ref_>(
                c"St24__cpp2rust_callable_baseIiJR6PersonEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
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
        this: LvalueRef<std___cpp2rust_callable_base_int__Person_ref_>,
        __a0: LvalueRef<Person>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Person_ref_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__Person_ref_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__Person_ref_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Person_ref_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Person_ref_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__Person_ref_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Person_ref_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__Person_ref_,
    #[offset(8)]
    #[byte_size(8)]
    f_: std___cpp2rust_mem_fn_int_Person_ptr_,
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Person_ref__VTable =
        std___cpp2rust_callable_base_int__Person_ref__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
            >(
                c"St19__cpp2rust_callableISt17__cpp2rust_mem_fnIM6PersoniEiJRS1_EE"
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>() { return Some(Box::new(__p.clone())); }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>(offset_of_field!(std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
        >,
        __a0: LvalueRef<Person>,
    ) -> i32 {
        std___cpp2rust_callable_base_int__Person_ref_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__Person_ref_> {
        std___cpp2rust_callable_base_int__Person_ref_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__Person_ref_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: LvalueRef<Const<std___cpp2rust_mem_fn_int_Person_ptr_>>,
    ) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__Person_ref_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_mem_fn_int_Person_ptr_>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__Person_ref_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
        field!(this, f_).write(*f.upgrade().deref());
    }
    pub fn call(this: LvalueRef<Self>, args: LvalueRef<Person>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                std___cpp2rust_mem_fn_int_Person_ptr_::operator_call_2_struct_Person_ref(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer()
            .read();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Person_ref_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_3(Ptr::<i8>::from_string_literal(
                    b"St17__cpp2rust_mem_fnIM6PersoniE",
                ))
            })
            .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__Person_ref_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
        field!(this, f_).write(field!(_a0, f_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__Person_ref_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<Field_Person__std_basic_string_char__ >, rest_2: RvalueRef<Field_Person__int_ >, rest_3: RvalueRef<Field_Person__double_ >, ) { let first = first.as_pointer(); let rest_2 = rest_2.as_pointer(); let rest_3 = rest_3.as_pointer(); std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest_2 ).clone() ), RvalueRef::bind((rest_3 ).clone() )) ;
field!(this, element).write(( *first.upgrade().deref()  ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__,
    #[offset(32)]
    #[byte_size(16)]
    pub element: Field_Person__std_basic_string_char__,
}
impl std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { fn default() -> Self { { std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { __base : <std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ >::default() , element : <Field_Person__std_basic_string_char__ >::default() , } } } }
impl std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<Field_Person__int_>,
        rest: RvalueRef<Field_Person__double_>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__Field_Person__double__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_2__Field_Person__double__,
    #[offset(16)]
    #[byte_size(16)]
    pub element: Field_Person__int_,
}
impl std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    fn default() -> Self {
        {
            std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
                __base: <std___cpp2rust_tuple_elements_2__Field_Person__double__>::default(),
                element: <Field_Person__int_>::default(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Field_Person__double_>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(16)]
    pub element: Field_Person__double_,
}
impl std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    fn default() -> Self {
        {
            std___cpp2rust_tuple_elements_2__Field_Person__double__ {
                __base: <std___cpp2rust_tuple_elements_3_>::default(),
                element: <Field_Person__double_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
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
pub struct std___cpp2rust_indices_0__1__2_ {}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__std_basic_string_char__>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__>,
    >,
) -> LvalueRef<Const<Field_Person__int_>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__Field_Person__double__>>,
) -> LvalueRef<Const<Field_Person__double_>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, __elements).write(<std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >::default() );
    }
}
impl std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        values_0: RvalueRef<Field_Person__std_basic_string_char__>,
        values_1: RvalueRef<Field_Person__int_>,
        values_2: RvalueRef<Field_Person__double_>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() ), RvalueRef::bind((values_2 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double___unusable
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(48)]
pub struct std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { #[offset(0)] #[byte_size(48)] pub __elements : std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ , }
pub fn get_7(
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__std_basic_string_char__>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_8(
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__int_>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_5(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_9(
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__double_>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn __cpp2rust_apply_10(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
    mut _a2: std___cpp2rust_indices_0__1__2_,
) {
    let f = f.as_pointer();
    let t = t.const_cast();
    {
        __invoke_1(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_7(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_8(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_9(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
    return;
}
pub fn apply_11(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) {
    let f = f.as_pointer();
    let t = t.const_cast();
    {
        __cpp2rust_apply_10(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1__2_>::default(),
        )
    };
    return;
}
pub fn end_12(arr_: Ptr<i32>) -> Ptr<i32> {
    return arr_.offset((4_u64) as isize);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_mem_fn_int_Person_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    member_: DataMemberPointer,
}
impl std___cpp2rust_mem_fn_int_Person_ptr_ {
    pub fn constructor_1(this: Ptr<Self>, mut member: DataMemberPointer) {
        field!(this, member_).write(member);
    }
    pub fn operator_call_2_struct_Person_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Person>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let args = args.as_pointer();
        return LvalueRef::bind(
            ({
                __invoke_2(
                    LvalueRef::bind(field_ptr!(this, member_)),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
pub fn mem_fn_13(mut member: DataMemberPointer) -> std___cpp2rust_mem_fn_int_Person_ptr_ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_int_Person_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_int_Person_ptr_::constructor_1(__v.as_pointer(), member);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Field_Person__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub ptr: DataMemberPointer,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Field_Person__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub ptr: DataMemberPointer,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Field_Person__double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub ptr: DataMemberPointer,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(48)]
pub struct Meta_Person__std_basic_string_char___int__double_ {
    #[offset(0)]
    #[byte_size(48)]
    pub f:
        std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__,
}
impl Meta_Person__std_basic_string_char___int__double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::construct_1(field_ptr!(this, f)) ;
    }
    pub fn each_1_struct_Show(this: LvalueRef<Const<Self>>, c: LvalueRef<Person>, fn_: Show) {
        let this = this.const_cast();
        let c = c.as_pointer();
        let fn_: Value<Show> = Rc::new(RefCell::new(fn_));
        {
            temporary!(__tmp_0: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(lambda!(
                        Generic,
                        {
                            let fn_: Ptr<Show> = fn_.as_pointer();
                            let c: Ptr<Person> = (c).clone();
                        },
                        |x_0: LvalueRef<Const<Field_Person__std_basic_string_char__>>,
                         x_1: LvalueRef<Const<Field_Person__int_>>,
                         x_2: LvalueRef<Const<Field_Person__double_>>| {
                            let x_0 = x_0.const_cast();
                            let x_1 = x_1.const_cast();
                            let x_2 = x_2.const_cast();
                            {
                                Show::operator_call_1(
                                    LvalueRef::bind((fn_).clone()),
                                    field!(x_0, name).cloned(),
                                    LvalueRef::bind((c).member::<Vec<i8>>(field!(x_0, ptr).read())),
                                );
                                {
                                    Show::operator_call_2(
                                        LvalueRef::bind((fn_).clone()),
                                        field!(x_1, name).cloned(),
                                        LvalueRef::bind((c).member::<i32>(field!(x_1, ptr).read())),
                                    );
                                    Show::operator_call_3_double(
                                        LvalueRef::bind((fn_).clone()),
                                        field!(x_2, name).cloned(),
                                        LvalueRef::bind((c).member::<f64>(field!(x_2, ptr).read())),
                                    )
                                }
                            };
                        }
                    )))
                );
                apply_11(
                    RvalueRef::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind(field_ptr!(this, f)),
                )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Person {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(32)]
    pub age: i32,
    #[offset(40)]
    pub h: f64,
}
impl Person {
    pub fn meta() -> Meta_Person__std_basic_string_char___int__double_ {
        return {
            temporary!(__tmp_1: Value<Field_Person__std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<Field_Person__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<Field_Person__double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<Meta_Person__std_basic_string_char___int__double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::constructor_3_2(field_ptr!(__v.as_pointer(), f), RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(Field_Person__std_basic_string_char__ { name : Ptr::<i8 >::from_string_literal(b"name" ) , ptr : DataMemberPointer::from_offset(offset_of_field!(Person, name) as isize) , } ))) ), RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(Field_Person__int_ { name : Ptr::<i8 >::from_string_literal(b"age" ) , ptr : DataMemberPointer::from_offset(offset_of_field!(Person, age) as isize) , } ))) ), RvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(Field_Person__double_ { name : Ptr::<i8 >::from_string_literal(b"h" ) , ptr : DataMemberPointer::from_offset(offset_of_field!(Person, h) as isize) , } ))) )) ;
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Person>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, age).write({ (*_a0.upgrade().deref()).age });
        field!(this, h).write({ (*_a0.upgrade().deref()).h });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, name).write(vec![0]);
        field!(this, age).write(0_i32);
        field!(this, h).write(0_f64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Show {}
impl Show {
    pub fn operator_call_1(this: LvalueRef<Const<Self>>, mut n: Ptr<i8>, s: LvalueRef<Vec<i8>>) {
        let this = this.const_cast();
        let s = s.as_pointer();
        printf!(b"%s=%s ", (n).clone(), s.decay());
    }
    pub fn operator_call_2(this: LvalueRef<Const<Self>>, mut n: Ptr<i8>, i: LvalueRef<i32>) {
        let this = this.const_cast();
        let i = i.as_pointer();
        printf!(b"%s=%d ", (n).clone(), i.with_mut(|__v| __v.postfix_inc()));
    }
    pub fn operator_call_3_double(this: LvalueRef<Const<Self>>, mut n: Ptr<i8>, d: LvalueRef<f64>) {
        let this = this.const_cast();
        let d = d.as_pointer();
        printf!(b"%s=%.1f ", (n).clone(), d.read());
        {
            d.with_mut(|__v| *__v = *__v * 2_f64)
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Chain_Sum_ {}
impl Chain_Sum_ {
    pub fn add(this: LvalueRef<Self>, mut x: i32) -> LvalueRef<Sum> {
        let this = this.as_pointer();
        let __rhs = x;
        {
            field!(
                ({ Chain_Sum_::self_(LvalueRef::bind(this.clone()),) }).as_pointer(),
                total
            )
            .with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind(
            ({ Chain_Sum_::self_(LvalueRef::bind(this.clone())) }).as_pointer(),
        );
    }
    fn self_(this: LvalueRef<Self>) -> LvalueRef<Sum> {
        let this = this.as_pointer();
        return LvalueRef::bind(((this).clone()).derived_ptr::<Sum>(offset_of_field!(Sum, __base)));
    }
    pub fn when_2_class__lambda_at_policies_and_mixins_cpp_157_33_(
        this: LvalueRef<Self>,
        mut c: bool,
        f: FnPtr<fn(LvalueRef<Sum>)>,
    ) -> LvalueRef<Sum> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(LvalueRef<Sum>)>> = Rc::new(RefCell::new(f));
        if c {
            {
                (*f.borrow()).call(LvalueRef::bind(
                    ({ Chain_Sum_::self_(LvalueRef::bind(this.clone())) }).as_pointer(),
                ))
            };
        }
        return LvalueRef::bind(
            ({ Chain_Sum_::self_(LvalueRef::bind(this.clone())) }).as_pointer(),
        );
    }
    pub fn when_2_class__lambda_at_policies_and_mixins_cpp_158_34_(
        this: LvalueRef<Self>,
        mut c: bool,
        f: FnPtr<fn(LvalueRef<Sum>)>,
    ) -> LvalueRef<Sum> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(LvalueRef<Sum>)>> = Rc::new(RefCell::new(f));
        if c {
            {
                (*f.borrow()).call(LvalueRef::bind(
                    ({ Chain_Sum_::self_(LvalueRef::bind(this.clone())) }).as_pointer(),
                ))
            };
        }
        return LvalueRef::bind(
            ({ Chain_Sum_::self_(LvalueRef::bind(this.clone())) }).as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Sum {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Chain_Sum_,
    #[offset(0)]
    pub total: i32,
}
impl Sum {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Sum {
    fn default() -> Self {
        {
            Sum {
                __base: <Chain_Sum_>::default(),
                total: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Mixed_A1__B1_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: A1,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: B1,
}
impl Mixed_A1__B1_ {
    pub fn constructor_1(this: Ptr<Self>, mut m_0: A1, mut m_1: B1) {
        field!(this, __base).write(m_0);
        field!(this, __base_1).write(m_1);
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ({ A1::value(LvalueRef::bind(field_ptr!(this, __base))) })
            + ({ B1::value(LvalueRef::bind(field_ptr!(this, __base_1))) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct A1 {
    #[offset(0)]
    pub a: i32,
}
impl A1 {
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, a).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct B1 {
    #[offset(0)]
    pub b: i32,
}
impl B1 {
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, b).read() * 10;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Loud {}
impl Loud {
    pub fn log(mut s: Ptr<i8>) {
        printf!(b"<%s>", (s).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Quiet {}
impl Quiet {
    pub fn log(mut _a0: Ptr<i8>) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Stack_Loud__std_vector_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Loud,
    #[offset(0)]
    #[byte_size(24)]
    c_: CxxVector<i32>,
}
impl Stack_Loud__std_vector_ {
    pub fn push(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            Loud::log(Ptr::<i8>::from_string_literal(b"push"))
        };
        CxxVector::push_back((field_ptr!(this, c_)).bind_lvalue(), x);
    }
    pub fn pop(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut x: i32 = ({ ((*this.upgrade().deref()).c_).back() }).read();
        CxxVector::pop_back((field_ptr!(this, c_)).bind_lvalue());
        return x;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Stack_Loud__std_vector_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        CxxVector::construct(field_ptr!(this, c_), ((field_ptr!(_a0, c_)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<Loud>::default());
        CxxVector::construct(field_ptr!(this, c_), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Stack_Quiet__std_vector_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Quiet,
    #[offset(0)]
    #[byte_size(24)]
    c_: CxxVector<i32>,
}
impl Stack_Quiet__std_vector_ {
    pub fn push(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            Quiet::log(Ptr::<i8>::from_string_literal(b"push"))
        };
        CxxVector::push_back((field_ptr!(this, c_)).bind_lvalue(), x);
    }
    pub fn pop(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut x: i32 = ({ ((*this.upgrade().deref()).c_).back() }).read();
        CxxVector::pop_back((field_ptr!(this, c_)).bind_lvalue());
        return x;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(((*this.upgrade().deref()).c_).empty());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Stack_Quiet__std_vector_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        CxxVector::construct(field_ptr!(this, c_), ((field_ptr!(_a0, c_)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<Quiet>::default());
        CxxVector::construct(field_ptr!(this, c_), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Gate {
    #[offset(0)]
    #[byte_size(16)]
    state_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Gate>, i32) -> i32>>,
    #[offset(16)]
    n_: i32,
}
impl Gate {
    fn closed(this: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = this.as_pointer();
        if k == 1 {
            field!(this, state_).write(MemberFunctionPointer::new(FnPtr::<
                fn(LvalueRef<Gate>, i32) -> i32,
            >::new(Gate::open)));
        }
        return 0;
    }
    fn open(this: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = this.as_pointer();
        field!(this, n_).with_mut(|__v| {
            __v.prefix_inc();
        });
        if k == 2 {
            field!(this, state_).write(MemberFunctionPointer::new(FnPtr::<
                fn(LvalueRef<Gate>, i32) -> i32,
            >::new(Gate::closed)));
        }
        return field!(this, n_).read();
    }
    pub fn feed(this: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = this.as_pointer();
        return {
            ({ ((*this.upgrade().deref()).state_).clone() })
                .call(LvalueRef::bind((this).clone()), k)
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Gate {
    fn default() -> Self {
        {
            Gate {
                state_: MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Gate>, i32) -> i32>::new(
                    Gate::closed,
                )),
                n_: 0,
            }
        }
    }
}
thread_local!(
    pub static value_15: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_0_ {}
thread_local!(
    pub static value_16: Value<i32> = Rc::new(RefCell::new(1));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_1_ {}
thread_local!(
    pub static value_17: Value<i32> = Rc::new(RefCell::new(
        value_18.with(|rc| *rc.borrow()) + value_19.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_12_ {}
thread_local!(
    pub static value_18: Value<i32> = Rc::new(RefCell::new(
        value_19.with(|rc| *rc.borrow()) + value_20.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_11_ {}
thread_local!(
    pub static value_19: Value<i32> = Rc::new(RefCell::new(
        value_20.with(|rc| *rc.borrow()) + value_21.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_10_ {}
thread_local!(
    pub static value_20: Value<i32> = Rc::new(RefCell::new(
        value_21.with(|rc| *rc.borrow()) + value_22.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_9_ {}
thread_local!(
    pub static value_21: Value<i32> = Rc::new(RefCell::new(
        value_22.with(|rc| *rc.borrow()) + value_23.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_8_ {}
thread_local!(
    pub static value_22: Value<i32> = Rc::new(RefCell::new(
        value_23.with(|rc| *rc.borrow()) + value_24.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_7_ {}
thread_local!(
    pub static value_23: Value<i32> = Rc::new(RefCell::new(
        value_24.with(|rc| *rc.borrow()) + value_25.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_6_ {}
thread_local!(
    pub static value_24: Value<i32> = Rc::new(RefCell::new(
        value_25.with(|rc| *rc.borrow()) + value_26.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_5_ {}
thread_local!(
    pub static value_25: Value<i32> = Rc::new(RefCell::new(
        value_26.with(|rc| *rc.borrow()) + value_27.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_4_ {}
thread_local!(
    pub static value_26: Value<i32> = Rc::new(RefCell::new(
        value_27.with(|rc| *rc.borrow()) + value_16.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_3_ {}
thread_local!(
    pub static value_27: Value<i32> = Rc::new(RefCell::new(
        value_16.with(|rc| *rc.borrow()) + value_15.with(|rc| *rc.borrow()),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fib_2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Bits {
    #[offset(0)]
    #[bits(0, 3)]
    pub a: u32,
    #[offset(0)]
    #[bits(3, 5)]
    pub b: u32,
    #[offset(1)]
    #[bits(8, 4)]
    pub c: i32,
    #[offset(1)]
    #[bits(12, 1)]
    pub d: bool,
    #[offset(4)]
    #[bits(32, 7)]
    pub e: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct anon_28 {
    #[offset(0)]
    pub lo: u8,
    #[offset(1)]
    pub hi: u8,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct Num {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl Num {
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
    pub fn u(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
    pub fn b(this: Ptr<Self>) -> Ptr<anon_28> {
        this.reinterpret_cast()
    }
}
pub fn pick_29(arr: Ptr<i32>, mut i: isize) -> LvalueRef<i32> {
    return LvalueRef::bind(arr.offset((i) as isize));
}
thread_local!(
    pub static table_30: Value<Box<[FnPtr<fn(i32) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                {
                    return x + 1;
                }
            }),
            FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                {
                    return x * 2;
                }
            }),
            FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                {
                    return -x;
                }
            }),
        ])));
);
pub fn fill_31(mut grid: Ptr<Box<[i32]>>, mut rows: i32) {
    {
        let mut i: i32 = 0;
        'loop_: while i < rows {
            'for_body: {
                {
                    let __begin2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(grid.offset((i) as isize).decay()));
                    let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new(
                        grid.offset((i) as isize).decay().offset((3_i64) as isize),
                    ));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let x: Ptr<i32> = (*__begin2.borrow()).clone();
                        x.write(
                            { i * 3 } + {
                                (((x).clone() - grid.offset((i) as isize).decay()) as i64) as i32
                            },
                        );
                    }
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<Person> = Rc::new(RefCell::new(Person {
        name: {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"Ann")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        age: 30,
        h: 1.5_f64,
    }));
    let _dtor_p = DestroyGuard::new(&p);
    {
        temporary!(__tmp_4: Value<Meta_Person__std_basic_string_char___int__double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Meta_Person__std_basic_string_char___int__double_::each_1_struct_Show(
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new({ Person::meta() }))
                )),
                LvalueRef::bind(p.as_pointer()),
                <Show>::default(),
            )
        }
    };
    {
        temporary!(__tmp_5: Value<Meta_Person__std_basic_string_char___int__double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Meta_Person__std_basic_string_char___int__double_::each_1_struct_Show(
                LvalueRef::bind(temporary!(
                    __tmp_5 = Rc::new(RefCell::new({ Person::meta() }))
                )),
                LvalueRef::bind(p.as_pointer()),
                <Show>::default(),
            )
        }
    };
    printf!(b"\n");
    let s: Value<Sum> = Rc::new(RefCell::new(<Sum>::default()));
    printf!(
        b"%d ",
        field!(
            ({
                Chain_Sum_::when_2_class__lambda_at_policies_and_mixins_cpp_158_34_(
                    LvalueRef::bind(field_ptr!(
                        ({
                            Chain_Sum_::when_2_class__lambda_at_policies_and_mixins_cpp_157_33_(
                                LvalueRef::bind(field_ptr!(
                                    ({
                                        Chain_Sum_::add(
                                            LvalueRef::bind(field_ptr!(
                                                ({
                                                    Chain_Sum_::add(
                                                        LvalueRef::bind(field_ptr!(
                                                            s.as_pointer(),
                                                            __base
                                                        )),
                                                        1,
                                                    )
                                                })
                                                .as_pointer(),
                                                __base
                                            )),
                                            2,
                                        )
                                    })
                                    .as_pointer(),
                                    __base
                                )),
                                true,
                                FnPtr::<fn(LvalueRef<Sum>)>::new(|x: LvalueRef<Sum>| {
                                    let x = x.as_pointer();
                                    {
                                        Chain_Sum_::add(LvalueRef::bind(field_ptr!(x, __base)), 10)
                                    };
                                }),
                            )
                        })
                        .as_pointer(),
                        __base
                    )),
                    false,
                    FnPtr::<fn(LvalueRef<Sum>)>::new(|x: LvalueRef<Sum>| {
                        let x = x.as_pointer();
                        {
                            Chain_Sum_::add(LvalueRef::bind(field_ptr!(x, __base)), 100)
                        };
                    }),
                )
            })
            .as_pointer(),
            total
        )
        .read()
    );
    {
        temporary!(__tmp_6: Value<Mixed_A1__B1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            Mixed_A1__B1_::sum(LvalueRef::bind(temporary!(
                __tmp_6,
                Mixed_A1__B1_::constructor_1(__tmp_6.as_pointer(), A1 { a: 1 }, B1 { b: 2 })
            )))
        })
    };
    object!(l, Stack_Loud__std_vector_::constructor_1());
    {
        Stack_Loud__std_vector_::push(LvalueRef::bind(l.as_pointer()), 3)
    };
    object!(q, Stack_Quiet__std_vector_::constructor_1());
    {
        Stack_Quiet__std_vector_::push(LvalueRef::bind(q.as_pointer()), 4)
    };
    printf!(
        b"%d%d%d\n",
        { Stack_Loud__std_vector_::pop(LvalueRef::bind(l.as_pointer()),) },
        { Stack_Quiet__std_vector_::pop(LvalueRef::bind(q.as_pointer()),) },
        ({ Stack_Quiet__std_vector_::to_bool(LvalueRef::bind(q.as_pointer()),) }) as i32
    );
    let g: Value<Gate> = Rc::new(RefCell::new(<Gate>::default()));
    {
        temporary!(__tmp_8: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_7: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<i32>> = temporary!(
            __tmp_7 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_8 = Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 5, 2, 5,]))))
                    .decay(),
                5
            )))
        );
        let __begin1: Value<Ptr<i32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<i32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut k: i32 = (*__begin1.borrow()).read();
            printf!(b"%d", { Gate::feed(LvalueRef::bind(g.as_pointer()), k,) });
        }
    }
    printf!(b" %d\n", value_17.with(|rc| *rc.borrow()));
    let mut b: Bits = <Bits>::default();
    {
        match ({ 9_u32 }, &mut (b.a)) {
            (__tmp_9, __tmp_10) => {
                (*__tmp_10) = (__tmp_9) & 0x7;
            }
        }
    };
    b.b = 31_u32;
    b.c = -3_i32;
    b.d = true;
    {
        match ({ 200_u32 }, &mut (b.e)) {
            (__tmp_11, __tmp_12) => {
                (*__tmp_12) = (__tmp_11) & 0x7f;
            }
        }
    };
    {
        match ({}, &mut (b.b)) {
            (_, __tmp_13) => {
                (*__tmp_13) = ((*__tmp_13).wrapping_add(1)) & 0x1f;
            }
        }
    };
    printf!(
        b"%u %u %d %d %u %zu\n",
        b.a as i32,
        b.b as i32,
        b.c,
        b.d as i32,
        b.e as i32,
        8usize
    );
    let n: Value<Num> = Rc::new(RefCell::new(<Num>::default()));
    Num::f(n.as_pointer()).write(1_f32);
    printf!(b"%x ", Num::u(n.as_pointer()).read());
    Num::u(n.as_pointer()).write(4660_u32);
    printf!(
        b"%x %x\n",
        field!(Num::b(n.as_pointer()), lo).read() as i32,
        field!(Num::b(n.as_pointer()), hi).read() as i32
    );
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
    {
        ({ pick_29(arr.decay(), 2_isize) })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 5)
    };
    let mut e: Ptr<i32> = { end_12(arr.decay()) };
    printf!(
        b"%d %td %d %d %d\n",
        { (*arr.borrow())[(2) as usize] },
        ((e).clone() - arr.decay()) as i64,
        {
            ({
                let __idx0 = (0) as usize;
                table_30.with(|rc| rc.borrow()[__idx0].clone())
            })
            .call(1)
        },
        {
            ({
                let __idx0 = (1) as usize;
                table_30.with(|rc| rc.borrow()[__idx0].clone())
            })
            .call(4)
        },
        {
            ({
                let __idx0 = (2) as usize;
                table_30.with(|rc| rc.borrow()[__idx0].clone())
            })
            .call(5)
        }
    );
    let grid: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
    {
        fill_31(grid.decay(), 2)
    };
    printf!(
        b"%d %d %d\n",
        (*grid.borrow())[(1) as usize][(2) as usize],
        ((grid.decay().offset((1) as isize)).read())[(1) as usize],
        (grid.decay().decay().offset((2) as isize)).read()
    );
    {
        ({
            (lambda!(
                {
                    let x: Value<i32> = Rc::new(RefCell::new(3));
                    let arr: Ptr<i32> = arr.decay();
                },
                || {
                    (*x.borrow_mut()) += elem!(arr, 0).read();
                    printf!(b"%d ", *x.borrow());
                }
            ))
            .clone()
        })
        .call()
    };
    let rec: Value<FnPtr<Generic>> =
        Rc::new(RefCell::new(lambda!(Generic, {}, |self_: LvalueRef<
            FnPtr<Generic>,
        >,
                                                   mut k: i32|
         -> i32 {
            let self_ = self_.as_pointer();
            return if k != 0 {
                ({ k } + {
                    {
                        ({ (*self_.upgrade().deref()).clone() })
                            .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                            .call(LvalueRef::bind((self_).clone()), k - 1)
                    }
                })
            } else {
                0
            };
        })));
    printf!(b"%d ", {
        (*rec.borrow())
            .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
            .call(LvalueRef::bind(rec.as_pointer()), 10)
    });
    object!(mf, std_function_int__Person_ref__, |mf| {
        temporary!(__tmp_14: Value<std___cpp2rust_mem_fn_int_Person_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__Person_ref__::constructor_5_1(
            mf.clone(),
            RvalueRef::bind(temporary!(
                __tmp_14 = Rc::new(RefCell::new({
                    mem_fn_13(DataMemberPointer::from_offset(
                        offset_of_field!(Person, age) as isize,
                    ))
                }))
            )),
        )
    });
    printf!(b"%d ", {
        std_function_int__Person_ref__::operator_call(
            LvalueRef::bind(mf.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
        )
    });
    let mut i: i32 = 5;
    i += 7;
    {
        let mut z: i32 = i & 1;
        switch!(match z {
            __v if __v == 0 => {
                printf!(b"even ");
            }
            _ => {
                printf!(b"d\n");
            }
        })
    };
    0
}
pub fn allocator_allocate_32(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_33(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_35(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_36(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn type_info_of_3(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_37> = (*first_38.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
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
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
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
    return LvalueRef::bind(field_ptr!(*first_38.with(Value::clone).borrow(), info));
}
pub fn allocator_operator_EqualEqual_39(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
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
thread_local!(
    static first_38: Value<Ptr<Node_37>> = Rc::new(RefCell::new(Ptr::<Node_37>::null()));
);
impl CopyAssignable for std_function_int__Person_ref__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Person_ref__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__Person_ref__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Person_ref__::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = value_15.with(|_| ());
    let _ = value_16.with(|_| ());
    let _ = value_17.with(|_| ());
    let _ = value_18.with(|_| ());
    let _ = value_19.with(|_| ());
    let _ = value_20.with(|_| ());
    let _ = value_21.with(|_| ());
    let _ = value_22.with(|_| ());
    let _ = value_23.with(|_| ());
    let _ = value_24.with(|_| ());
    let _ = value_25.with(|_| ());
    let _ = value_26.with(|_| ());
    let _ = value_27.with(|_| ());
    let _ = table_30.with(|_| ());
}
