extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(f: RvalueRef<std_reference_wrapper_int__int__>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            std_reference_wrapper_int__int__::operator_call_4_int(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(f: LvalueRef<std_reference_wrapper_int__int__>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            std_reference_wrapper_int__int__::operator_call_4_int(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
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
impl std_function_int__int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<std_reference_wrapper_int__int__noexcept_>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int__int__::make_17_class_std_reference_wrapper_int__int__noexcept_(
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
pub struct std_function_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__int_>,
}
impl std_function_int__int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                args,
            )
        };
    }
    fn make_17_class_std_reference_wrapper_int__int__noexcept_(
        f: RvalueRef<std_reference_wrapper_int__int__noexcept_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__int__ {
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
#[byte_size(16)]
pub struct std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: std_reference_wrapper_int__int__noexcept_,
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
            >(c"St19__cpp2rust_callableISt17reference_wrapperIDoFiiEEiJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>() { return Some(Box::new(__p.clone())); }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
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
            Const<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: LvalueRef<Const<std_reference_wrapper_int__int__noexcept_>>,
    ) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<std_reference_wrapper_int__int__noexcept_>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).clone());
    }
    pub fn call(this: LvalueRef<Self>, args: i32) -> i32 {
        let this = this.as_pointer();
        let args: Value<i32> = Rc::new(RefCell::new(args));
        {
            return {
                std_reference_wrapper_int__int__noexcept_::operator_call_4_int(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    RvalueRef::bind(args.as_pointer()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_2(Ptr::<i8>::from_string_literal(
                    b"St17reference_wrapperIDoFiiEE",
                ))
            })
            .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
        field!(this, f_).write(field!(_a0, f_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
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
        field!(this, element).write(*first.upgrade().deref());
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
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1___unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
pub fn get_4(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reference_wrapper_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    function_: FnPtr<fn(i32) -> i32>,
}
impl std_reference_wrapper_int__int__ {
    pub fn constructor_1(this: Ptr<Self>, function: FnPtr<fn(i32) -> i32>) {
        field!(this, function_).write((function).clone());
    }
    pub fn to_Optionunsafefni32_i32(this: LvalueRef<Const<Self>>) -> FnPtr<fn(i32) -> i32> {
        let this = this.const_cast();
        return field!(this, function_).cloned();
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> FnPtr<fn(i32) -> i32> {
        let this = this.const_cast();
        return field!(this, function_).cloned();
    }
    pub fn operator_call_4_int(this: LvalueRef<Const<Self>>, params: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let params = params.as_pointer();
        return { field!(this, function_).cloned().call(params.read()) };
    }
    pub fn operator_call_4_int_ref(this: LvalueRef<Const<Self>>, params: LvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let params = params.as_pointer();
        return { field!(this, function_).cloned().call(params.read()) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reference_wrapper_int__int__noexcept_ {
    #[offset(0)]
    #[byte_size(8)]
    function_: FnPtr<fn(i32) -> i32>,
}
impl std_reference_wrapper_int__int__noexcept_ {
    pub fn constructor_1(this: Ptr<Self>, function: FnPtr<fn(i32) -> i32>) {
        field!(this, function_).write((function).clone());
    }
    pub fn operator_call_4_int(this: LvalueRef<Const<Self>>, params: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let params = params.as_pointer();
        return { field!(this, function_).cloned().call(params.read()) };
    }
    pub fn operator_call_4_int_ref(this: LvalueRef<Const<Self>>, params: LvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let params = params.as_pointer();
        return { field!(this, function_).cloned().call(params.read()) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____
{
    #[offset(0)]
    #[byte_size(8)]
    function_: FnPtr<
        fn(LvalueRef<Vec<i8>>, ParameterObject<std_unique_ptr_int__std_default_delete_int__>),
    >,
}
impl std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_1(this: Ptr<Self>, function: FnPtr<fn(LvalueRef<Vec<i8> >,ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,)> , ) { field!(this, function_).write((  function   ).clone() ); } pub fn operator_call_4_class_std_basic_string_char__ref_class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , params_0: LvalueRef<Vec<i8> >, params_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.const_cast(); let params_0 = params_0.as_pointer(); let params_1 = params_1.as_pointer(); { temporary!(__tmp_0: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __callee = field!(this , function_).cloned() ; temporary!(__tmp_0, std_unique_ptr_int__std_default_delete_int__::constructor_6(__tmp_0.as_pointer(), RvalueRef::bind((params_1 ).clone() )) ); __callee .call ( LvalueRef ::bind ( (params_0 ).clone() ) , ParameterObject::bind(__tmp_0.as_pointer()) , ) }   } ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_1_ {}
thread_local!(
    pub static _1_5: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: LvalueRef<std_reference_wrapper_int__int__ >, bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = f.as_pointer(); let bound = bound.const_cast(); field!(this, __base).write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__std_reference_wrapper_int__int____void_ >::default() ); field!(this, f_).write(( *f.upgrade().deref()  ).clone() ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, bound_), LvalueRef::bind((bound ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base:
        std___cpp2rust_bind_result_std___cpp2rust_deduced__std_reference_wrapper_int__int____void_,
    #[offset(0)]
    #[byte_size(8)]
    f_: std_reference_wrapper_int__int__,
    #[offset(8)]
    #[byte_size(1)]
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ { pub fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args = args.as_pointer(); return   { std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_reference_wrapper_int__int____struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_reference_wrapper_int__int____struct_std___cpp2rust_placeholder_1____0_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0_ , args: RvalueRef<i32 >, ) -> i32 { let self_ = self_.as_pointer(); let args = args.as_pointer(); let bound : Ptr< std_tuple_std___cpp2rust_placeholder_1__ > = field_ptr!(self_ , bound_) ;
;
;
{ return   { __invoke_1 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , RvalueRef ::bind ( (  { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind ( (  { get_4 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) , ) }   ;
} panic!("ub: non-void function does not return a value") } }
pub fn __cpp2rust_nth_argument_6(arg: RvalueRef<i32>) -> RvalueRef<i32> {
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
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub fn get_1_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_pointer();
        let args = args.as_pointer();
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_6(RvalueRef::bind((args).clone())) }).as_pointer(),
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
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_reference_wrapper_int__int____void_
{}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ { }pub fn bind_7 ( f: LvalueRef<std_reference_wrapper_int__int__ >, args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__{
    let f = f.as_pointer();
    let args = args.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((f ).clone() ), LvalueRef::bind((args ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_8(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
pub fn twice_9(mut x: i32) -> i32 {
    return 2 * x;
}
pub fn next_10(mut x: i32) -> i32 {
    return x + 1;
}
pub fn append_11(
    s: LvalueRef<Vec<i8>>,
    p: ParameterObject<std_unique_ptr_int__std_default_delete_int__>,
) {
    let p = p.as_pointer();
    let s = s.as_pointer();
    {
        let mut __tmp_1 = {
            i32::format_into(
                ({
                    std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                        (p).clone(),
                    ))
                })
                .as_pointer()
                .read(),
                &mut std::fmt::NumBuffer::new(),
            )
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
        };
        s.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_1).chars()));
    };
}
pub fn apply_12(f: std_reference_wrapper_int__int__noexcept_, x: i32) -> i32 {
    let f: Value<std_reference_wrapper_int__int__noexcept_> = Rc::new(RefCell::new(f));
    let x: Value<i32> = Rc::new(RefCell::new(x));
    return {
        std_reference_wrapper_int__int__noexcept_::operator_call_4_int_ref(
            LvalueRef::bind(f.as_pointer()),
            LvalueRef::bind(x.as_pointer()),
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        f,
        std_reference_wrapper_int__int__::constructor_1(FnPtr::<fn(i32) -> i32>::new(twice_9))
    );
    let copy: Value<std_reference_wrapper_int__int__> =
        Rc::new(RefCell::new((*f.borrow()).clone()));
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std_reference_wrapper_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d %d\n",
            {
                temporary!(__tmp_2 = Rc::new(RefCell::new(4)));
                std_reference_wrapper_int__int__::operator_call_4_int(
                    LvalueRef::bind(f.as_pointer()),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            },
            {
                let __object = temporary!(
                    __tmp_3 = Rc::new(RefCell::new({
                        ref_13(FnPtr::<fn(i32) -> i32>::new(twice_9))
                    }))
                );
                temporary!(__tmp_4 = Rc::new(RefCell::new(5)));
                std_reference_wrapper_int__int__::operator_call_4_int(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            },
            {
                ({ std_reference_wrapper_int__int__::get(LvalueRef::bind(copy.as_pointer())) })
                    .call(6)
            },
            { apply_12({ ref_14(FnPtr::<fn(i32) -> i32>::new(next_10),) }, 7,) }
        )
    };
    let __rhs = {
        let __v: Value<std_reference_wrapper_int__int__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reference_wrapper_int__int__::constructor_1(
            __v.as_pointer(),
            FnPtr::<fn(i32) -> i32>::new(next_10),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    (*copy.borrow_mut()) = __rhs;
    let plain: FnPtr<fn(i32) -> i32> = {
        std_reference_wrapper_int__int__::to_Optionunsafefni32_i32(LvalueRef::bind(
            copy.as_pointer(),
        ))
    };
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new(1)));
                std_reference_wrapper_int__int__::operator_call_4_int(
                    LvalueRef::bind(copy.as_pointer()),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                )
            },
            { plain.call(2,) },
            (({ std_reference_wrapper_int__int__::get(LvalueRef::bind(copy.as_pointer()),) })
                == FnPtr::<fn(i32) -> i32>::new(next_10)) as i32
        )
    };
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"n")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    let add : Value<std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____ > = Rc::new(RefCell::new(  { ref_15 ( FnPtr::<fn(LvalueRef<Vec<i8> >,ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,)>::new(append_11) , ) }   )) ;
    {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = add.as_pointer();
            temporary!(__tmp_6, {
                temporary!(__tmp_7 = Rc::new(RefCell::new(3)));
                make_unique_8(__tmp_6.as_pointer(), RvalueRef::bind(__tmp_7.as_pointer()))
            });
            std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____ :: operator_call_4_class_std_basic_string_char__ref_class_std_unique_ptr_int_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( text .as_pointer() ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , )
        }
    };
    printf!(b"%s\n", text.decay());
    object!(
        mut all,
        CxxVector<std_reference_wrapper_int__int__>,
        |all| {
            temporary!(__tmp_8: Value<Box<[ std_reference_wrapper_int__int__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            CxxVector::construct(
                all,
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_8, {
                        std_reference_wrapper_int__int__::constructor_1(
                            __tmp_8.as_pointer().decay().offset(0),
                            FnPtr::<fn(i32) -> i32>::new(twice_9),
                        );
                        std_reference_wrapper_int__int__::constructor_1(
                            __tmp_8.as_pointer().decay().offset(1),
                            FnPtr::<fn(i32) -> i32>::new(next_10),
                        );
                        (__tmp_8.as_pointer().decay().offset(2)).write((*f.borrow()).clone());
                    })
                    .decay(),
                    3,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            )
        }
    );
    let x: Value<i32> = Rc::new(RefCell::new(1));
    {
        let __begin1: Value<RandomAccessIterator<std_reference_wrapper_int__int__>> =
            Rc::new(RefCell::new((all).begin()));
        let __end1: Value<RandomAccessIterator<std_reference_wrapper_int__int__>> =
            Rc::new(RefCell::new((all).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let g: Ptr<std_reference_wrapper_int__int__> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let __rhs = {
                std_reference_wrapper_int__int__::operator_call_4_int_ref(
                    LvalueRef::bind((g).clone()),
                    LvalueRef::bind(x.as_pointer()),
                )
            };
            (*x.borrow_mut()) = __rhs;
        }
    }
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_9 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_10 = Rc::new(RefCell::new((v).end())));
                temporary!(__tmp_11 = Rc::new(RefCell::new((v).begin())));
                transform_16(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_9.as_pointer()),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    ParameterObject::bind(__tmp_11.as_pointer()),
                    { ref_13(FnPtr::<fn(i32) -> i32>::new(twice_9)) },
                )
            };
        }
    };
    object!(h, std_function_int__int__, |h| {
        temporary!(__tmp_12: Value<std_reference_wrapper_int__int__noexcept_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__int__::constructor_5_1(
            h.clone(),
            RvalueRef::bind(temporary!(
                __tmp_12 = Rc::new(RefCell::new({
                    ref_14(FnPtr::<fn(i32) -> i32>::new(next_10))
                }))
            )),
        )
    });
    {
        temporary!(__tmp_13: Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d %d\n",
            { *x.borrow() },
            (v).element(2_usize).read(),
            { std_function_int__int__::operator_call(LvalueRef::bind(h.as_pointer()), 8,) },
            {
                let __object = temporary!(
                    __tmp_13 = Rc::new(RefCell::new({
                        bind_7(
                            LvalueRef::bind(f.as_pointer()),
                            LvalueRef::bind(_1_5.with(|v| v.as_pointer())),
                        )
                    }))
                );
                temporary!(__tmp_14 = Rc::new(RefCell::new(9)));
                std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , )
            }
        )
    };
    {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<std_reference_wrapper_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_15 = Rc::new(RefCell::new(10)));
                invoke_17(
                    LvalueRef::bind(f.as_pointer()),
                    RvalueRef::bind(__tmp_15.as_pointer()),
                )
            }) + ({
                temporary!(
                    __tmp_16 = Rc::new(RefCell::new({
                        ref_13(FnPtr::<fn(i32) -> i32>::new(twice_9))
                    }))
                );
                temporary!(__tmp_17 = Rc::new(RefCell::new(1)));
                __invoke_0(
                    RvalueRef::bind(__tmp_16.as_pointer()),
                    RvalueRef::bind(__tmp_17.as_pointer()),
                )
            })
        )
    };
    0
}
pub fn invoke_17(f: LvalueRef<std_reference_wrapper_int__int__>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return {
        __invoke_1(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    };
}
pub fn transform_16(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op: std_reference_wrapper_int__int__,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<std_reference_wrapper_int__int__> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = {
                std_reference_wrapper_int__int__::operator_call_4_int_ref(
                    LvalueRef::bind(op.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            };
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn ref_13(object: FnPtr<fn(i32) -> i32>) -> std_reference_wrapper_int__int__ {
    return {
        let __v: Value<std_reference_wrapper_int__int__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reference_wrapper_int__int__::constructor_1(__v.as_pointer(), (object).clone());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn ref_14(object: FnPtr<fn(i32) -> i32>) -> std_reference_wrapper_int__int__noexcept_ {
    return {
        let __v: Value<std_reference_wrapper_int__int__noexcept_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reference_wrapper_int__int__noexcept_::constructor_1(
            __v.as_pointer(),
            (object).clone(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn ref_15 ( object : FnPtr<fn(LvalueRef<Vec<i8> >,ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,)> , ) -> std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____{
    return {
        let __v: Value<std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____::constructor_1(__v.as_pointer(), (object ).clone() ) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn allocator_allocate_18(
    self_: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_reference_wrapper_int__int__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_reference_wrapper_int__int__> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_19(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_20(
    _a0: LvalueRef<Const<CxxAllocator<std_reference_wrapper_int__int__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_21(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut object: Ptr<std_reference_wrapper_int__int__>,
    args: LvalueRef<Const<std_reference_wrapper_int__int__>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_reference_wrapper_int__int__>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_23(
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
pub fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut object: Ptr<std_reference_wrapper_int__int__>,
    args: RvalueRef<std_reference_wrapper_int__int__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_reference_wrapper_int__int__>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_25(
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
pub fn allocator_destroy_26(
    _a0: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut object: Ptr<std_reference_wrapper_int__int__>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_27(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn type_info_of_2(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_28> = (*first_29.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_28 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_29.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_29.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_29.with(Value::clone).borrow(), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_28 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_28>,
}
thread_local!(
    static first_29: Value<Ptr<Node_28>> = Rc::new(RefCell::new(Ptr::<Node_28>::null()));
);
impl Constructor<(LvalueRef<Const<Self>>,)> for std_reference_wrapper_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_reference_wrapper_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl ConversionFunction<Self> for std_reference_wrapper_int__int__ {
    fn convert(__return: Ptr<Self>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(from.read());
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
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = _1_5.with(|_| ());
}
