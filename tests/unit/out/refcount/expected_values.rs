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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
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
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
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
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_array_new_length {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_array_new_length::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                    .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                        std_bad_array_new_length,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_array_new_length>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_bad_array_new_length {
    fn delete_virtual(__p: Ptr<std_bad_array_new_length>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_array_new_length");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_alloc::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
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
pub fn __cpp2rust_construct_1(object: LvalueRef<Noisy>, args: RvalueRef<Noisy>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_2((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_3(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_4((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_5(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_6((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_7(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_8((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_9(object: LvalueRef<Vec<i8>>, args: RvalueRef<Ptr<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_10((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_11(object: LvalueRef<i64>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_12((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __invoke_13(
    __return: Ptr<std_expected_double__ParseError_>,
    f: RvalueRef<FnPtr<fn(Ptr<std_expected_double__ParseError_>, f64)>>,
    args: RvalueRef<f64>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), args.read())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_14(f: RvalueRef<FnPtr<fn(f64) -> f64>>, args: RvalueRef<f64>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(
    __return: Ptr<Vec<i8>>,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<ParseError>)>>,
    args: RvalueRef<ParseError>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            temporary!(__tmp_0: Value<ParseError > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_0,
                    ParseError::constructor_3(
                        __tmp_0.as_pointer(),
                        RvalueRef::bind((args).clone())
                    )
                );
                ({ (*f.upgrade().deref()).clone() }).call(
                    __return.clone(),
                    ParameterObject::bind(__tmp_0.as_pointer()),
                )
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_16(
    f: RvalueRef<FnPtr<fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_>>,
    args: RvalueRef<ParseError>,
) -> std_expected_double__int_ {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_17(
    __return: Ptr<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    f: RvalueRef<FnPtr<fn(Ptr< std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)> >,
) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_18(f: RvalueRef<FnPtr<fn(i32)>>, args: RvalueRef<i32>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(args.read())
        };
        return;
    }
}
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_3_1(this: Ptr<Self>, error: RvalueRef<Vec<i8>>) {
        let error = error.as_pointer();
        field!(this, error_).write(error.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(32)]
    error_: Vec<i8>,
}
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, error_)
            .write(field!(_a0, error_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
    pub fn error_8(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, error_).as_pointer());
    }
}
impl std_unexpected_const_char_ptr_ {
    pub fn constructor_3_1(this: Ptr<Self>, error: Ptr<i8>) {
        field!(this, error_).write((error).clone());
    }
}
impl std_unexpected_const_char_ptr_ {
    pub fn constructor_3_2(this: Ptr<Self>, error: Ptr<i8>) {
        field!(this, error_).write((error).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_unexpected_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    error_: Ptr<i8>,
}
impl std_unexpected_const_char_ptr_ {
    pub fn error_11(this: RvalueRef<Self>) -> RvalueRef<Ptr<i8>> {
        let this = this.as_pointer();
        return RvalueRef::bind(field_ptr!(this, error_));
    }
}
impl std_unexpected_ParseError_ {
    pub fn constructor_3_1(this: Ptr<Self>, error: RvalueRef<ParseError>) {
        let error = error.as_pointer();
        ParseError::constructor_3(field_ptr!(this, error_), RvalueRef::bind((error).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
}
impl std_unexpected_ParseError_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args_1: RvalueRef<i32>,
        args_2: Ptr<i8>,
    ) {
        let args_1 = args_1.as_pointer();
        field!(this, error_).write(ParseError {
            pos: (args_1.read()),
            what: {
                let mut __bytes = (args_2).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_unexpected_ParseError_ {
    #[offset(0)]
    #[byte_size(40)]
    error_: ParseError,
}
impl std_unexpected_ParseError_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_unexpected_ParseError_>) {
        let _a0 = _a0.as_pointer();
        ParseError::constructor_3(
            field_ptr!(this, error_),
            RvalueRef::bind(field_ptr!(_a0, error_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
    pub fn error_11(this: RvalueRef<Self>) -> RvalueRef<ParseError> {
        let this = this.as_pointer();
        return RvalueRef::bind(field_ptr!(this, error_));
    }
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_9_1(this: Ptr<Self>, other: RvalueRef<std_unexpected_const_char_ptr_>) {
        let other = other.as_pointer();
        std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_1(field_ptr!(this, __base), unexpect_20 .with(|rc| *rc.borrow()) , RvalueRef::bind((  { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_2(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_2(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__22: Value<bool> = Rc::new(RefCell::new((false) && (false)));
);
thread_local!(
    static copies__25: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__28: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__31: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__36: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) && ({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        }) {
            swap(
                ((anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21))).clone())
                    .bind_lvalue(),
                ((anon_21::value_(field_ptr!(field_ptr!(other, __base), anon_21))).clone())
                    .bind_lvalue(),
            );
        } else if (!({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        })) && (!({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        })) {
            swap(
                ((anon_21::error_(field_ptr!(field_ptr!(this, __base), anon_21))).clone())
                    .bind_lvalue(),
                ((anon_21::error_(field_ptr!(field_ptr!(other, __base), anon_21))).clone())
                    .bind_lvalue(),
            );
        } else if !({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind((other ).clone()) , LvalueRef ::bind ( (this ).clone() ) , )
            };
        } else {
            let error: Value<Vec<i8>> = Rc::new(RefCell::new(
                anon_21::error_(field_ptr!(field_ptr!(other, __base), anon_21))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            ));
            let _dtor_error = DestroyGuard::new(&error);
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind((other ).clone()) , )
            };
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_Noisy ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( (anon_21::value_(field_ptr!(field_ptr!(this , __base) , anon_21) ) ).clone() ) , )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
            };
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
            };
        }
    }
    pub fn operator_arrow_26(this: LvalueRef<Self>) -> Ptr<Noisy> {
        let this = this.as_pointer();
        return (anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21))).clone();
    }
    pub fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<Noisy> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_38(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_21::error_(field_ptr!(field_ptr!(this, __base), anon_21))).clone(),
        );
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut state: std_cpp2rust_expected_state = field!(field!(this, __base), state_).read();
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_none);
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            {
                <Noisy as Destructible>::destroy(LvalueRef::bind(
                    (anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21))).clone(),
                ))
            };
        } else {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_21::error_(field_ptr!(field_ptr!(this, __base), anon_21))).clone(),
            ));
        }
    }
    pub fn operator_assign_19_struct_Noisy(
        this: LvalueRef<Self>,
        value: RvalueRef<Noisy>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_struct_Noisy ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_21_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn error_or_43_const_char__ref_arr5arr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        other: Ptr<i8>,
    ) {
        let this = this.const_cast();
        if !({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            __return.write(
                (*anon_21::error_(field_ptr!(field_ptr!(this, __base), anon_21))
                    .upgrade()
                    .deref())
                .clone(),
            );
            return;
        }
        __return.write({
            let mut __bytes = (other).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    fn construct_value_61_struct_Noisy(this: LvalueRef<Self>, args: RvalueRef<Noisy>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_1(
                LvalueRef::bind(
                    (anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_3(
                LvalueRef::bind(
                    (anon_21::error_(field_ptr!(field_ptr!(this, __base), anon_21))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn assign_value_64_const_struct_Noisy_ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Noisy>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        if {
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            assign!(*anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21)) = value);
        } else {
            {
                object!(
                    object,
                    Noisy::constructor_2(LvalueRef::bind((value).clone()))
                );
                {
                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
                };
                {
                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_Noisy ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
    fn assign_value_64_struct_Noisy(this: LvalueRef<Self>, value: RvalueRef<Noisy>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if {
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            assign!(
                *anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21)) = RvalueRef(value)
            );
        } else {
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
            };
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_Noisy ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
            };
        }
    }
    fn assign_error_65_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let error = error.const_cast();
        if !({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                anon_21::error_(field_ptr!(field_ptr!(this, __base), anon_21))
                    .write({ (*error.upgrade().deref()).clone() });
            };
        } else {
            {
                let object: Value<Vec<i8>> =
                    Rc::new(RefCell::new((*error.upgrade().deref()).clone()));
                let _dtor_object = DestroyGuard::new(&object);
                {
                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
                };
                {
                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
    fn assign_error_65_const_char_ptr(this: LvalueRef<Self>, error: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                let mut __tmp_1 = { error.read() };
                let __s = (__tmp_1).to_c_bytes();
                anon_21::error_(field_ptr!(field_ptr!(this, __base), anon_21))
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
        } else {
            {
                let object: Value<Vec<i8>> = Rc::new(RefCell::new({
                    let mut __bytes = (error.read()).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }));
                let _dtor_object = DestroyGuard::new(&object);
                {
                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
                };
                {
                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
}
impl CopyAssignable
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if {
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        } {
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_const_struct_Noisy_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_21::value_(field_ptr!(field_ptr!(other , __base) , anon_21) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_21::error_(field_ptr!(field_ptr!(other , __base) , anon_21) ) ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_expected_double__ParseError_ {
    pub fn constructor_7_1(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_double__ParseError_ {
    pub fn constructor_9_2(this: Ptr<Self>, other: RvalueRef<std_unexpected_ParseError_>) {
        let other = other.as_pointer();
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_4_2(
            field_ptr!(this, __base),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(
                ({ std_unexpected_ParseError_::error_11(RvalueRef::bind((other).clone())) })
                    .as_pointer(),
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_double__ParseError_ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<ParseError>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_4_2(
            field_ptr!(this, __base),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_double__ParseError_ {
    pub fn constructor_14_4(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
        args: RvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_3_3(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_value_t>::default(),
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__40: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static copies__43: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__46: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__49: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__54: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(48)]
pub struct std_expected_double__ParseError_ {
    #[offset(0)]
    #[byte_size(48)]
    pub __base: std_cpp2rust_expected_storage_double__ParseError__false_,
}
impl std_expected_double__ParseError_ {
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn value_36(this: RvalueRef<Self>) -> RvalueRef<f64> {
        let this = this.as_pointer();
        if !({ std_expected_double__ParseError_::has_value(LvalueRef::bind(this.clone())) }) {
            {
                temporary!(__tmp_2: Value<ParseError > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(
                            <std_bad_expected_access_ParseError_ as ZeroInitialization>::zero_init(
                            ),
                        );
                        std_bad_expected_access_ParseError_::constructor_1(
                            __p.clone(),
                            ParameterObject::bind(temporary!(
                                __tmp_2,
                                ParseError::constructor_3(
                                    __tmp_2.as_pointer(),
                                    RvalueRef::bind(
                                        (anon_39::error_(field_ptr!(
                                            field_ptr!(this, __base),
                                            anon_39
                                        )))
                                        .clone()
                                    )
                                )
                            )),
                        );
                        __p
                    },
                    "bad_expected_access<ParseError>",
                    [
                        ("St19bad_expected_accessI10ParseErrorE", |__p| Box::new(__p)),
                        ("St19bad_expected_accessIvE", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                )
            };
        }
        return RvalueRef::bind(
            (anon_39::value_(field_ptr!(field_ptr!(this, __base), anon_39))).clone(),
        );
    }
    pub fn and_then_53_class__lambda_at_expected_values_cpp_67_28_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_double__ParseError_>,
        f: RvalueRef<FnPtr<fn(Ptr<std_expected_double__ParseError_>, f64)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::error_type, E>"
        );;
        if { std_expected_double__ParseError_::has_value(LvalueRef::bind(this.clone())) } {
            {
                __invoke_13(
                    __return.clone(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind(
                        (anon_39::value_(field_ptr!(field_ptr!(this, __base), anon_39))).clone(),
                    ),
                )
            };
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(
                (anon_39::error_(field_ptr!(field_ptr!(this, __base), anon_39))).clone(),
            ),
        );
        return;
    }
    pub fn or_else_54_class__lambda_at_expected_values_cpp_78_7_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_>>,
    ) -> std_expected_double__int_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::value_type, T>"
        );;
        if { std_expected_double__ParseError_::has_value(LvalueRef::bind(this.clone())) } {
            return {
                let __v: Value<std_expected_double__int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_expected_double__int_::constructor_10_1(
                    __v.as_pointer(),
                    in_place_0.with(|rc| *rc.borrow()),
                    RvalueRef::bind(
                        (anon_39::value_(field_ptr!(field_ptr!(this, __base), anon_39))).clone(),
                    ),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            __invoke_16(
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(
                    (anon_39::error_(field_ptr!(field_ptr!(this, __base), anon_39))).clone(),
                ),
            )
        };
    }
    pub fn transform_55_class__lambda_at_expected_values_cpp_68_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_double__ParseError_>,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_double__ParseError_::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_double__ParseError_::constructor_14_4(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(
                    (anon_39::value_(field_ptr!(field_ptr!(this, __base), anon_39))).clone(),
                ),
            );
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(
                (anon_39::error_(field_ptr!(field_ptr!(this, __base), anon_39))).clone(),
            ),
        );
        return;
    }
    pub fn transform_error_56_class__lambda_at_expected_values_cpp_69_35_(
        this: RvalueRef<Self>,
        __return: Ptr< std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<ParseError>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_double__ParseError_::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return.clone(), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((anon_39::value_(field_ptr!(field_ptr!(this , __base) , anon_39) ) ).clone() )) ;
            return;
        }
        std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_15_2(__return.clone(), <std_cpp2rust_invoke_error_t >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((anon_39::error_(field_ptr!(field_ptr!(this , __base) , anon_39) ) ).clone() )) ;
        return;
    }
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_15_2(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<ParseError>)>>,
        error: RvalueRef<ParseError>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_5_2(field_ptr!(this, __base), <std_cpp2rust_invoke_error_t >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((error ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__58: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static copies__59: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__60: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__61: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__62: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_57::value_(field_ptr!(field_ptr!(this, __base), anon_57))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_38(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_57::error_(field_ptr!(field_ptr!(this, __base), anon_57))).clone(),
        );
    }
}
impl std_expected_double__int_ {
    pub fn constructor_7_2(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        std_cpp2rust_expected_storage_double__int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_expected_double__int_ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_double__int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
thread_local!(
    static trivial__64: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copies__66: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__68: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__70: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__73: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_expected_double__int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_expected_storage_double__int__true_,
}
impl std_expected_double__int_ {
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn value_34(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        if !({ std_expected_double__int_::has_value(LvalueRef::bind(this.clone())) }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        anon_63::error_(field_ptr!(field_ptr!(this, __base), anon_63)).read(),
                    );
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            (anon_63::value_(field_ptr!(field_ptr!(this, __base), anon_63))).clone(),
        );
    }
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_pointer();
        std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__76: Value<bool> = Rc::new(RefCell::new((false) && (true)));
);
thread_local!(
    static copies__78: Value<bool> = Rc::new(RefCell::new((false) && (true)));
);
thread_local!(
    static moves__80: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__82: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__85: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base:
        std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_,
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_expected_std_unique_ptr_int__std_default_delete_int____int_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        if {
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::has_value(
                LvalueRef::bind((other).clone()),
            )
        } {
            {
                std_expected_std_unique_ptr_int__std_default_delete_int____int_::construct_value_61_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_75::value_(field_ptr!(field_ptr!(other , __base) , anon_75) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_std_unique_ptr_int__std_default_delete_int____int_::construct_error_62_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_75::error_(field_ptr!(field_ptr!(other , __base) , anon_75) ) ).clone() ) , )
            };
        }
    }
    pub fn operator_deref_28(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_75::value_(field_ptr!(field_ptr!(this, __base), anon_75))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn value_34(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        if !({
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::has_value(
                LvalueRef::bind(this.clone()),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        anon_75::error_(field_ptr!(field_ptr!(this, __base), anon_75)).read(),
                    );
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            (anon_75::value_(field_ptr!(field_ptr!(this, __base), anon_75))).clone(),
        );
    }
    pub fn value_36(
        this: RvalueRef<Self>,
    ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        if !({
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::has_value(
                LvalueRef::bind(this.clone()),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        anon_75::error_(field_ptr!(field_ptr!(this, __base), anon_75)).read(),
                    );
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return RvalueRef::bind(
            (anon_75::value_(field_ptr!(field_ptr!(this, __base), anon_75))).clone(),
        );
    }
    fn construct_value_61_class_std_unique_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_5(
                LvalueRef::bind(
                    (anon_75::value_(field_ptr!(field_ptr!(this, __base), anon_75))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_7(
                LvalueRef::bind(
                    (anon_75::error_(field_ptr!(field_ptr!(this, __base), anon_75))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(field_ptr!(this, __base), unexpect_20 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_12_2(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(i32)>>,
        args: RvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            __invoke_18(
                RvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
}
thread_local!(
    static trivial__88: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static copy_assigns__89: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static move_assigns__90: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn emplace(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_error_).read() {
            field!(field!(this, __base), has_error_).write(false);
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_87::error_(field_ptr!(field_ptr!(this, __base), anon_87))).clone(),
            ));
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(field!(field!(this, __base), has_error_).read());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(field!(field!(this, __base), has_error_).read());
    }
    pub fn error_26(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_87::error_(field_ptr!(field_ptr!(this, __base), anon_87))).clone(),
        );
    }
    pub fn error_27(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_87::error_(field_ptr!(field_ptr!(this, __base), anon_87))).clone(),
        );
    }
    pub fn operator_assign_18_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_48_const_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn and_then_32_class__lambda_at_expected_values_cpp_95_23_(
        this: LvalueRef<Self>,
        __return: Ptr<
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        f: RvalueRef<FnPtr<fn(Ptr< std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)> >,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::error_type, E>"
        );;
        if !(field!(field!(this, __base), has_error_).read()) {
            {
                __invoke_17(__return.clone(), RvalueRef::bind((f).clone()))
            };
            return;
        }
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_1(__return.clone(), unexpect_20 .with(|rc| *rc.borrow()) , LvalueRef::bind((anon_87::error_(field_ptr!(field_ptr!(this , __base) , anon_87) ) ).clone() )) ;
        return;
    }
    fn assign_error_48_const_char_ptr(this: LvalueRef<Self>, error: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if field!(field!(this, __base), has_error_).read() {
            {
                let mut __tmp_3 = { error.read() };
                let __s = (__tmp_3).to_c_bytes();
                anon_87::error_(field_ptr!(field_ptr!(this, __base), anon_87))
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
        } else {
            {
                std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_49_const_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (error ).clone() ) , )
            };
        }
    }
    fn construct_error_49_const_char_ptr(this: LvalueRef<Self>, args: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_9(
                LvalueRef::bind(
                    (anon_87::error_(field_ptr!(field_ptr!(this, __base), anon_87))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_error_).write(true);
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_7_2(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_12_1(this: Ptr<Self>, mut _a0: std_unexpect_t, args: LvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_2(field_ptr!(this, __base), unexpect_20 .with(|rc| *rc.borrow()) , LvalueRef::bind((args ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__92: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static copies__93: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__94: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__95: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__96: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn transform_55_class__lambda_at_expected_values_cpp_98_26_(
        this: RvalueRef<Self>,
        __return: Ptr<
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        f: RvalueRef<FnPtr<fn(i32)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if {
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_2(__return.clone(), <std_cpp2rust_invoke_value_t >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((anon_91::value_(field_ptr!(field_ptr!(this , __base) , anon_91) ) ).clone() )) ;
            return;
        }
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return.clone(), unexpect_20 .with(|rc| *rc.borrow()) , RvalueRef::bind((anon_91::error_(field_ptr!(field_ptr!(this , __base) , anon_91) ) ).clone() )) ;
        return;
    }
}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_1(this: Ptr<Self>, other: RvalueRef<std_expected_int__const_char_ptr_>) {
        let other = other.as_pointer();
        std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        if { std_expected_int__const_char_ptr_::has_value(LvalueRef::bind((other).clone())) } {
            {
                std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_expected_int__const_char_ptr_ :: operator_deref_30 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , )
            };
        } else {
            {
                std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_const_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_expected_int__const_char_ptr_::error_40 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , )
            };
        }
    }
}
thread_local!(
    static trivial__98: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static copies__100: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__102: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__104: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__107: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_deref_27(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_97::value_(field_ptr!(field_ptr!(this, __base), anon_97))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_97::error_(field_ptr!(field_ptr!(this, __base), anon_97))).clone(),
        );
    }
    fn construct_value_61_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_11(
                LvalueRef::bind(
                    (anon_97::value_(field_ptr!(field_ptr!(this, __base), anon_97))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_const_char_ptr(this: LvalueRef<Self>, args: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_9(
                LvalueRef::bind(
                    (anon_97::error_(field_ptr!(field_ptr!(this, __base), anon_97))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_expected_int__const_char_ptr_ {
    pub fn constructor_7_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_expected_storage_int__const_char_ptr__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_expected_int__const_char_ptr_ {
    pub fn constructor_12_2(this: Ptr<Self>, mut _a0: std_unexpect_t, args: Ptr<i8>) {
        std_cpp2rust_expected_storage_int__const_char_ptr__true_::constructor_4_2(
            field_ptr!(this, __base),
            unexpect_20.with(|rc| *rc.borrow()),
            (args).clone(),
        );
    }
}
thread_local!(
    static trivial__110: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copies__112: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__114: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__116: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__119: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_expected_int__const_char_ptr_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_expected_storage_int__const_char_ptr__true_,
}
impl std_expected_int__const_char_ptr_ {
    pub fn operator_deref_30(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_pointer();
        return RvalueRef::bind(
            (anon_109::value_(field_ptr!(field_ptr!(this, __base), anon_109))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_40(this: RvalueRef<Self>) -> RvalueRef<Ptr<i8>> {
        let this = this.as_pointer();
        return RvalueRef::bind(
            (anon_109::error_(field_ptr!(field_ptr!(this, __base), anon_109))).clone(),
        );
    }
}
impl std_expected_void__int_ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_error_storage_int__true_::constructor_2_1(
            field_ptr!(this, __base),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
thread_local!(
    static trivial__122: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static copy_assigns__123: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static move_assigns__124: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_expected_void__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_expected_error_storage_int__true_,
}
impl std_expected_void__int_ {
    pub fn value_25(this: RvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_error_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        anon_121::error_(field_ptr!(field_ptr!(this, __base), anon_121)).read(),
                    );
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
    }
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub fn constructor_11_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = list.as_pointer();
        std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((list ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static trivial__126: Value<bool> = Rc::new(RefCell::new((false) && (true)));
);
thread_local!(
    static copies__128: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__130: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__132: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__135: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct std_expected_std_vector_int__std_allocator_int____int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_,
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub fn operator_arrow_26(this: LvalueRef<Self>) -> Ptr<CxxVector<i32>> {
        let this = this.as_pointer();
        return (anon_125::value_(field_ptr!(field_ptr!(this, __base), anon_125))).clone();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn value_or_41_class_std_vector_int_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<CxxVector<i32>>,
        other: RvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let other = other.as_pointer();
        if {
            std_expected_std_vector_int__std_allocator_int____int_::has_value(LvalueRef::bind(
                this.clone(),
            ))
        } {
            CxxVector::construct(
                __return.clone(),
                (
                    ((anon_125::value_(field_ptr!(field_ptr!(this, __base), anon_125))).clone())
                        .bind_lvalue_const(),
                ),
            );
            return;
        }
        CxxVector::construct(__return.clone(), (((other).clone()).bind_rvalue(),));
        return;
    }
}
impl std_expected_bool__int_ {
    pub fn constructor_7_1(this: Ptr<Self>, value: RvalueRef<bool>) {
        let value = value.as_pointer();
        std_cpp2rust_expected_storage_bool__int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__138: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copies__140: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__142: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__144: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__147: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_expected_bool__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_expected_storage_bool__int__true_,
}
impl std_expected_bool__int_ {
    pub fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<bool> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_137::value_(field_ptr!(field_ptr!(this, __base), anon_137))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_expected_access_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_expected_access_void_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_void_>(c"St19bad_expected_accessIvE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_expected_access_void_>(
                    offset_of_field!(std_bad_expected_access_void_, __base),
                ),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_expected_access_void_>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_expected_access_void_ {
    fn delete_virtual(__p: Ptr<std_bad_expected_access_void_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    fn destroy_virtual(this: LvalueRef<std_bad_expected_access_void_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_expected_access_void_>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_expected_access_void_>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(
            b"bad access to std::expected without expected value",
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_bad_expected_access_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_expected_access_void_,
    #[offset(8)]
    error_: i32,
}
impl std_bad_expected_access_int_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_int_>(c"St19bad_expected_accessIiE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                    std_bad_expected_access_int_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                    std_bad_expected_access_int_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                    std_bad_expected_access_int_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_expected_access_void_>(
                    offset_of_field!(std_bad_expected_access_void_, __base),
                ),
            ))
        },
    };
}
impl std_bad_expected_access_int_ {
    fn delete_virtual(__p: Ptr<std_bad_expected_access_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    fn destroy_virtual(this: LvalueRef<std_bad_expected_access_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut error: i32) {
        std_bad_expected_access_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        field!(this, error_).write(error);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_expected_access_int_>>) {
        let _a0 = _a0.const_cast();
        std_bad_expected_access_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        field!(this, error_).write(field!(_a0, error_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_bad_expected_access_int_>) {
        let _a0 = _a0.as_pointer();
        std_bad_expected_access_void_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        field!(this, error_).write({ (*_a0.upgrade().deref()).error_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_bad_expected_access_ParseError_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_expected_access_void_,
    #[offset(8)]
    #[byte_size(40)]
    error_: ParseError,
}
impl std_bad_expected_access_ParseError_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_ParseError_>(
            c"St19bad_expected_accessI10ParseErrorE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_ParseError_>(offset_of_field!(
                    std_bad_expected_access_ParseError_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_ParseError_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_ParseError_>(offset_of_field!(
                    std_bad_expected_access_ParseError_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                    std_bad_expected_access_void_,
                    __base
                ))
                .derived_ptr::<std_bad_expected_access_ParseError_>(offset_of_field!(
                    std_bad_expected_access_ParseError_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_expected_access_void_>(
                    offset_of_field!(std_bad_expected_access_void_, __base),
                ),
            ))
        },
    };
}
impl std_bad_expected_access_ParseError_ {
    fn delete_virtual(__p: Ptr<std_bad_expected_access_ParseError_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_ParseError_ {
    fn destroy_virtual(this: LvalueRef<std_bad_expected_access_ParseError_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_ParseError_ {
    pub fn constructor_1(this: Ptr<Self>, error: ParameterObject<ParseError>) {
        let error = error.as_pointer();
        std_bad_expected_access_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        ParseError::constructor_3(field_ptr!(this, error_), RvalueRef::bind((error).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
    pub fn error_3(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<ParseError>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, error_));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_bad_expected_access_ParseError_>>,
    ) {
        let _a0 = _a0.const_cast();
        std_bad_expected_access_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        field!(this, error_).write(field!(_a0, error_).cloned());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_bad_expected_access_ParseError_>) {
        let _a0 = _a0.as_pointer();
        std_bad_expected_access_void_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        ParseError::constructor_3(
            field_ptr!(this, error_),
            RvalueRef::bind(field_ptr!(_a0, error_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unexpect_t {}
thread_local!(
    pub static unexpect_20: Value<std_unexpect_t> =
        Rc::new(RefCell::new(<std_unexpect_t>::default()));
);
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_ParseError_ {}
impl std_unexpected_ParseError_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_expected_unusable_true_ {}
impl std_cpp2rust_expected_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_expected_unusable_false_ {}
impl std_cpp2rust_expected_unusable_false_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_value_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_error_t {}
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_23: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_24: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_41: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_42: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_65: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_77: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_111: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_99: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_127: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_139: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std_in_place_t , args: RvalueRef<Vec<i8> >, ) { let args = args.as_pointer(); field!(this, anon_21).write(<anon_21 as ZeroInitialization>::zero_init()); { temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Noisy::constructor_1(anon_21::value_( field_ptr!(this, anon_21) ), ParameterObject::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) )))) ) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_21)));
 } }); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_4_1(this: Ptr<Self>, mut _a0: std_unexpect_t , args: RvalueRef<Ptr< i8 > >, ) { let args = args.as_pointer(); field!(this, anon_21).write({ let __u: Value<anon_21> = Rc::new(RefCell::new(<anon_21 as ZeroInitialization>::zero_init())); anon_21::error_(__u.as_pointer()).write( {let mut __bytes = ( args.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_21)));
 } }); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_21 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: Noisy,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub error_: Vec<i8>,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl anon_21 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Noisy> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, value_)
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, error_)
    }
}
impl Default for anon_21 {
    fn default() -> Self {
        <anon_21 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_21: anon_21,
    #[offset(32)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_value as i32 )   {   { <Noisy as Destructible>::destroy ( LvalueRef::bind((anon_21::value_(field_ptr!(this , anon_21) ) ).clone()) , ) }   ;
} else if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_error as i32 )   { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_21::error_(field_ptr!(this , anon_21) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_21)));
} }
impl std_cpp2rust_expected_storage_double__ParseError__false_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        field!(this, anon_39).write({
            let __u: Value<anon_39> =
                Rc::new(RefCell::new(<anon_39 as ZeroInitialization>::zero_init()));
            anon_39::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_39)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_double__ParseError__false_ {
    pub fn constructor_3_3(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
        args: RvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, anon_39).write({
            let __u: Value<anon_39> =
                Rc::new(RefCell::new(<anon_39 as ZeroInitialization>::zero_init()));
            anon_39::value_(__u.as_pointer()).write({
                __invoke_14(
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_39)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_double__ParseError__false_ {
    pub fn constructor_4_2(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<ParseError>) {
        let args = args.as_pointer();
        field!(this, anon_39).write(<anon_39 as ZeroInitialization>::zero_init());
        ParseError::constructor_3(
            anon_39::error_(field_ptr!(this, anon_39)),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_39)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(40)]
pub struct anon_39 {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(40)]
    pub error_: ParseError,
}
impl anon_39 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<ParseError> {
        field_ptr!(this, error_)
    }
}
impl Default for anon_39 {
    fn default() -> Self {
        <anon_39 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_cpp2rust_expected_storage_double__ParseError__false_ {
    #[offset(0)]
    #[byte_size(40)]
    pub anon_39: anon_39,
    #[offset(40)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_double__ParseError__false_ {}
impl Destructible for std_cpp2rust_expected_storage_double__ParseError__false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32)
        {
        } else if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_39::error_(field_ptr!(this, anon_39))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_39)));
    }
}
impl std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t , args: RvalueRef<f64 >, ) { let args = args.as_pointer(); field!(this, anon_57).write({ let __u: Value<anon_57> = Rc::new(RefCell::new(<anon_57 as ZeroInitialization>::zero_init())); anon_57::value_(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_57)));
 } }); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_5_2(this: Ptr<Self>, mut _a0: std_cpp2rust_invoke_error_t , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<ParseError >,)> >, error: RvalueRef<ParseError >, ) { let f = f.as_pointer(); let error = error.as_pointer(); field!(this, anon_57).write(<anon_57 as ZeroInitialization>::zero_init());   { __invoke_15 ( anon_57::error_( field_ptr!(this, anon_57) ) , RvalueRef ::bind ( (f ).clone() ) , RvalueRef ::bind ( (error ).clone() ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_57)));
 } }); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_57 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub error_: Vec<i8>,
}
impl anon_57 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, error_)
    }
}
impl Default for anon_57 {
    fn default() -> Self {
        <anon_57 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_57: anon_57,
    #[offset(32)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_value as i32 )   { ;
} else if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_error as i32 )   { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_57::error_(field_ptr!(this , anon_57) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_57)));
} }
impl std_cpp2rust_expected_storage_double__int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        field!(this, anon_63).write({
            let __u: Value<anon_63> =
                Rc::new(RefCell::new(<anon_63 as ZeroInitialization>::zero_init()));
            anon_63::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_63 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_63 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_expected_storage_double__int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_63: anon_63,
    #[offset(8)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_double__int__true_ {}
impl std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_75).write(<anon_75 as ZeroInitialization>::zero_init());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            anon_75::value_(field_ptr!(this, anon_75)),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_75)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(8)]
pub struct anon_75 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub value_: std_unique_ptr_int__std_default_delete_int__,
}
impl anon_75 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
        field_ptr!(this, value_)
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
impl Default for anon_75 {
    fn default() -> Self {
        <anon_75 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_75: anon_75,
    #[offset(8)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_75).write({
            let __u: Value<anon_75> =
                Rc::new(RefCell::new(<anon_75 as ZeroInitialization>::zero_init()));
            anon_75::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_75)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible
    for std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32)
        {
            {
                <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                    LvalueRef::bind((anon_75::value_(field_ptr!(this, anon_75))).clone()),
                )
            };
        } else if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_75)));
    }
}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t , args: RvalueRef<i32 >, ) { let args = args.as_pointer(); field!(this, anon_91).write({ let __u: Value<anon_91> = Rc::new(RefCell::new(<anon_91 as ZeroInitialization>::zero_init())); anon_91::value_(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_91)));
 } }); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_4_2(this: Ptr<Self>, mut _a0: std_unexpect_t , args: LvalueRef<Vec<i8> >, ) { let args = args.as_pointer(); field!(this, anon_91).write({ let __u: Value<anon_91> = Rc::new(RefCell::new(<anon_91 as ZeroInitialization>::zero_init())); anon_91::error_(__u.as_pointer()).write( (  *args.upgrade().deref()    ).clone() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_91)));
 } }); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_91 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub error_: Vec<i8>,
}
impl anon_91 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, error_)
    }
}
impl Default for anon_91 {
    fn default() -> Self {
        <anon_91 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_91: anon_91,
    #[offset(32)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_value as i32 )   { ;
} else if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_error as i32 )   { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_91::error_(field_ptr!(this , anon_91) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_91)));
} }
impl std_cpp2rust_expected_storage_int__const_char_ptr__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_109).write({
            let __u: Value<anon_109> =
                Rc::new(RefCell::new(<anon_109 as ZeroInitialization>::zero_init()));
            anon_109::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_int__const_char_ptr__true_ {
    pub fn constructor_4_2(this: Ptr<Self>, mut _a0: std_unexpect_t, args: Ptr<i8>) {
        field!(this, anon_109).write({
            let __u: Value<anon_109> =
                Rc::new(RefCell::new(<anon_109 as ZeroInitialization>::zero_init()));
            anon_109::error_(__u.as_pointer()).write((args).clone());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_109 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_109 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Ptr<i8>> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_expected_storage_int__const_char_ptr__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_109: anon_109,
    #[offset(8)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__const_char_ptr__true_ {}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_97 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub error_: Vec<i8>,
}
impl anon_97 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, error_)
    }
}
impl Default for anon_97 {
    fn default() -> Self {
        <anon_97 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_97: anon_97,
    #[offset(32)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, anon_97).write({ let __u: Value<anon_97> = Rc::new(RefCell::new(<anon_97 as ZeroInitialization>::zero_init())); anon_97::none_(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_97)));
 } }); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none ); } }
impl Destructible for std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_value as i32 )   { ;
} else if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_error as i32 )   { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_97::error_(field_ptr!(this , anon_97) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_97)));
} }
impl std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<CxxInitializerList<i32>>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_125).write(<anon_125 as ZeroInitialization>::zero_init());
        CxxVector::construct(
            anon_125::value_(field_ptr!(this, anon_125)),
            (
                ((Rc::new(RefCell::new((*args.upgrade().deref()).clone()))).as_pointer())
                    .bind_parameter_object(),
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_125)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct anon_125 {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(24)]
    pub value_: CxxVector<i32>,
}
impl anon_125 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<CxxVector<i32>> {
        field_ptr!(this, value_)
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
impl Default for anon_125 {
    fn default() -> Self {
        <anon_125 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_ {
    #[offset(0)]
    #[byte_size(24)]
    pub anon_125: anon_125,
    #[offset(24)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_ {}
impl Destructible
    for std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32)
        {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_125::value_(field_ptr!(this, anon_125))).clone(),
            ));
        } else if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_125)));
    }
}
impl std_cpp2rust_expected_storage_bool__int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<bool>) {
        let args = args.as_pointer();
        field!(this, anon_137).write({
            let __u: Value<anon_137> =
                Rc::new(RefCell::new(<anon_137 as ZeroInitialization>::zero_init()));
            anon_137::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_137 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_137 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<bool> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_expected_storage_bool__int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_137: anon_137,
    #[offset(4)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_bool__int__true_ {}
impl std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std_unexpect_t , args: RvalueRef<Vec<i8> >, ) { let args = args.as_pointer(); field!(this, anon_87).write({ let __u: Value<anon_87> = Rc::new(RefCell::new(<anon_87 as ZeroInitialization>::zero_init())); anon_87::error_(__u.as_pointer()).write( args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_87)));
 } }); field!(this, has_error_).write(true ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_87 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub error_: Vec<i8>,
}
impl anon_87 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, error_)
    }
}
impl Default for anon_87 {
    fn default() -> Self {
        <anon_87 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_87: anon_87,
    #[offset(32)]
    pub has_error_: bool,
}
impl std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, anon_87).write({ let __u: Value<anon_87> = Rc::new(RefCell::new(<anon_87 as ZeroInitialization>::zero_init())); anon_87::none_(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_87)));
 } }); field!(this, has_error_).write(false ); } }
impl Destructible for std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if field!(this , has_error_).read() { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_87::error_(field_ptr!(this , anon_87) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_87)));
} }
impl std_cpp2rust_expected_error_storage_int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_121).write({
            let __u: Value<anon_121> =
                Rc::new(RefCell::new(<anon_121 as ZeroInitialization>::zero_init()));
            anon_121::error_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_error_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_121 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_121 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_expected_error_storage_int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_121: anon_121,
    #[offset(4)]
    pub has_error_: bool,
}
impl std_cpp2rust_expected_error_storage_int__true_ {}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__int_ {}
impl std_expected_double__int_ {}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__const_char_ptr_ {}
impl std_expected_int__const_char_ptr_ {}
impl std_expected_void__int_ {}
impl std_expected_std_vector_int__std_allocator_int____int_ {}
impl std_expected_bool__int_ {}
pub fn operator_eq_199(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if {
        ({
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , )
        }) as i32
    } != {
        ({
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((b ).clone()) , )
        }) as i32
    } {
        return false;
    }
    return if {
        std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , )
    } {
        ({
            (  { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_27 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast().read()
        } == {
            (  { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_27 ( LvalueRef::bind((b ).clone()) , ) }   ).const_cast().read()
        })
    } else {
        (&(*(  { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_37 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast().upgrade().deref()) ) == (&(*(  { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_37 ( LvalueRef::bind((b ).clone()) , ) }   ).const_cast().upgrade().deref()) )
    };
}
pub fn operator_eq_200(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<Const<i64>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , )
    }) && ({
        (  { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_27 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast().read()
    } == { b.read() });
}
pub fn operator_eq_201(
    a: LvalueRef<
        Const<
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ( ! (   { std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , ) }   ) ) && ( (&(*(  { std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_26 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast().upgrade().deref()) ) == (&(*(  { std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind((b ).clone()) , ) }   ).const_cast().upgrade().deref()) ) ) ;
}
pub fn operator_eq_202(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ( ! (   { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , ) }   ) ) && ( (&(*(  { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_37 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast().upgrade().deref()) ) == (&(*(  { std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind((b ).clone()) , ) }   ).const_cast().upgrade().deref()) ) ) ;
}
pub fn swap_203(
    a: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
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
#[byte_size(40)]
pub struct std_invalid_argument {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl std_invalid_argument {
    fn delete_virtual(__p: Ptr<std_invalid_argument>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_invalid_argument>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_out_of_range {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl std_out_of_range {
    fn delete_virtual(__p: Ptr<std_out_of_range>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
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
#[is_three_way_comparable]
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
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return (p).clone();
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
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
pub fn operator_eq_204(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_205(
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Noisy {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl Noisy {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, n).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"+")))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*this.upgrade().deref()).n))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                });
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Noisy>>) {
        let o = o.const_cast();
        field!(this, n).write(((*o.upgrade().deref()).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"c")))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*this.upgrade().deref()).n))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                });
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Noisy>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_pointer();
        field!(this, n).write(field!(o, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"m")))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*this.upgrade().deref()).n))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                });
            }
        };
    }
}
impl Destructible for Noisy {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"-")))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*this.upgrade().deref()).n))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                });
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
pub fn make_206(
    __return: Ptr<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    mut i: i32,
) {
    if i < 0 {
        {
            temporary!(__tmp_5: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(__return.clone(), RvalueRef::bind(temporary!(__tmp_5, std_unexpected_const_char_ptr_::constructor_3_1(__tmp_5.as_pointer(), Ptr::<i8 >::from_string_literal(b"negative" ) ) ) ))
        };
        return;
    }
    {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_2(__return.clone(), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new({let mut __s = (Ptr::<i8 >::from_string_literal(b"n" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_7 = Rc::new(RefCell::new(i32::format_into( i  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} ))) ))
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct ParseError {
    #[offset(0)]
    pub pos: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub what: Vec<i8>,
}
impl ParseError {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<ParseError>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ field!(this, pos).read() } == { field!(_a0, pos).read() })
            && ((&(*this.upgrade().deref()).what) == (&(*_a0.upgrade().deref()).what));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<ParseError>) {
        let _a0 = _a0.as_pointer();
        field!(this, pos).write({ (*_a0.upgrade().deref()).pos });
        field!(this, what).write(field!(_a0, what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, what)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, pos).write(0_i32);
        field!(this, what).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, what)));
            }
        });
    }
}
pub fn number_207(__return: Ptr<std_expected_double__ParseError_>, s: LvalueRef<Const<Vec<i8>>>) {
    let s = s.const_cast();
    match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || {
        let n: Value<usize> = Rc::new(RefCell::new(0_usize));
        let d: Value<f64> = Rc::new(RefCell::new({
            stod_208(LvalueRef::bind((s).clone()), n.as_pointer())
        }));
        if { *n.borrow() } != { (*s.upgrade().deref()).len() - 1 } {
            {
                temporary!(__tmp_9: Value<ParseError > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_8: Value<std_unexpected_ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_expected_double__ParseError_::constructor_9_2(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_8,
                        std_unexpected_ParseError_::constructor_3_1(
                            __tmp_8.as_pointer(),
                            RvalueRef::bind(temporary!(
                                __tmp_9 = Rc::new(RefCell::new(ParseError {
                                    pos: ((*n.borrow()) as i32),
                                    what: {
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"trailing"))
                                                .to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    },
                                }))
                            ))
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
        }
        std_expected_double__ParseError_::constructor_7_1(
            __return.clone(),
            RvalueRef::bind(d.as_pointer()),
        );
        return ::libcc2rs::Flow::Return(());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
            {
                {
                    temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_10: Value<std_unexpected_ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_expected_double__ParseError_::constructor_9_2(
                        __return.clone(),
                        RvalueRef::bind(temporary!(
                            __tmp_10,
                            std_unexpected_ParseError_::constructor_4_2(
                                __tmp_10.as_pointer(),
                                in_place_0.with(|rc| *rc.borrow()),
                                RvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(0)))),
                                Ptr::<i8>::from_string_literal(b"not a number")
                            )
                        )),
                    )
                };
                return;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn divide_209(__return: Ptr<std_expected_double__ParseError_>, mut a: f64, mut b: f64) {
    if b == 0_f64 {
        {
            temporary!(__tmp_13: Value<ParseError > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<std_unexpected_ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_double__ParseError_::constructor_9_2(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_12,
                    std_unexpected_ParseError_::constructor_3_1(
                        __tmp_12.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_13 = Rc::new(RefCell::new(ParseError {
                                pos: -1_i32,
                                what: {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"zero")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            }))
                        ))
                    )
                )),
            )
        };
        return;
    }
    {
        temporary!(__tmp_14: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_double__ParseError_::constructor_7_1(
            __return.clone(),
            RvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(a / b)))),
        )
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(
            a,
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| ({ make_206(a.clone(), 1,) })
        );
        object!(
            b,
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |b| ({ make_206(b.clone(), -1_i32,) })
        );
        {
            match ({
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*( { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(a .as_pointer() ) , ) } ) .upgrade().deref()) . n  )));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                    });
                    libcc2rs::cout()
                }
            },)
            {
                (__tmp_15,) => {
                    __tmp_15.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(b .as_pointer() ) , ) }   ).as_pointer().upgrade().deref())  )));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                });
            }
        };
        {
            swap_203(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        };
        {
            match ({
                match (
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"| ")))
                        });
                        libcc2rs::cout()
                    },
                    {
                        field!(  { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(b .as_pointer() ) , ) }   , n).cloned()
                    },
                ) {
                    (__tmp_17, mut __tmp_18) => {
                        __tmp_17.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_18)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                    });
                    libcc2rs::cout()
                }
            },)
            {
                (__tmp_16,) => {
                    __tmp_16.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(a .as_pointer() ) , ) }   ).as_pointer().upgrade().deref())  )));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                });
            }
        };
        assign!(a = b);
        {
            temporary!(__tmp_19: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_19,
                    std_unexpected_const_char_ptr_::constructor_3_2(
                        __tmp_19.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"gone")
                    )
                );
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_21_const_char_ptr ( LvalueRef::bind(b .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , )
            }
        };
        {
            match (
                {
                    match (
                        {
                            match (
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"| ")))
                                    });
                                    libcc2rs::cout()
                                },
                                {
                                    (  { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(a .as_pointer() ) , ) }   ).as_pointer().with(|__s| ( __s ) . n .clone())
                                },
                            ) {
                                (__tmp_22, mut __tmp_23) => {
                                    __tmp_22.with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes(&__tmp_23))
                                    });
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                                });
                                libcc2rs::cout()
                            }
                        },
                        {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_43_const_char__ref_arr5arr ( LvalueRef::bind(b .as_pointer() ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"none" ) , )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        },
                    ) {
                        (__tmp_21, mut __tmp_24) => {
                            __tmp_21
                                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_24)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                        });
                        libcc2rs::cout()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_43_const_char__ref_arr5arr ( LvalueRef::bind(a .as_pointer() ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"none" ) , )
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_20, mut __tmp_25) => {
                    __tmp_20.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_25)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                });
            }
        };
        {
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<Noisy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_26,
                    Noisy::constructor_1(
                        __tmp_26.as_pointer(),
                        ParameterObject::bind(temporary!(
                            __tmp_27 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"fresh")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ))
                    )
                );
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_Noisy ( LvalueRef::bind(a .as_pointer() ) , RvalueRef ::bind ( __tmp_26.as_pointer() ) , )
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"| ")))
            });
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
    {
        temporary!(__tmp_29: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_28: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_28 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_29 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"1.5"),
                        Ptr::<i8>::from_string_literal(b"2x"),
                        Ptr::<i8>::from_string_literal(b"zz"),
                        Ptr::<i8>::from_string_literal(b"0"),
                    ])))
                )
                .decay(),
                4
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = (*__begin1.borrow()).read();
            object!(r,  std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___  , |r| { temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_32: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_34: Value<FnPtr<fn(Ptr< std_expected_double__ParseError_ > ,f64 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_31: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_35: Value<FnPtr<fn(f64 ,) -> f64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_30: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<ParseError >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = temporary!(__tmp_30,   { let __object = temporary!(__tmp_31,   { let __object = temporary!(__tmp_32,   { temporary!(__tmp_33 = Rc::new(RefCell::new({let mut __bytes = (s ).to_c_bytes(); __bytes.push(0); __bytes} ))); number_207 ( __tmp_32.as_pointer() , LvalueRef ::bind ( __tmp_33.as_pointer() ) , ) }   ); temporary!(__tmp_34 = Rc::new(RefCell::new(FnPtr::<fn(Ptr< std_expected_double__ParseError_ > ,f64 ,)>::new ( | __return: Ptr< std_expected_double__ParseError_ > , mut d : f64 , | { {   { divide_209 ( __return.clone() , 3_f64 , d , ) }   ;
return ;
;
} } ) ))); std_expected_double__ParseError_::and_then_53_class__lambda_at_expected_values_cpp_67_28_ ( RvalueRef::bind(__object) , __tmp_31.as_pointer() , RvalueRef ::bind ( __tmp_34.as_pointer() ) , ) }   ); temporary!(__tmp_35 = Rc::new(RefCell::new(FnPtr::<fn(f64 ,) -> f64 >::new ( | mut d : f64 , | -> f64 { { return   d + 1_f64   ;
} } ) ))); std_expected_double__ParseError_::transform_55_class__lambda_at_expected_values_cpp_68_29_ ( RvalueRef::bind(__object) , __tmp_30.as_pointer() , RvalueRef ::bind ( __tmp_35.as_pointer() ) , ) }   ); temporary!(__tmp_36 = Rc::new(RefCell::new(FnPtr::<fn(Ptr< Vec<i8> > ,ParameterObject<ParseError >,)>::new ( | __return: Ptr< Vec<i8> > , e : ParameterObject<ParseError > , | { { let e = e.as_pointer(); __return .write ( { temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s =  {let mut r =  field!(e, what).cloned()  ; r.pop(); (Ptr::<i8 >::from_string_literal(b"@" ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r}  ; __s.append_chars(( *temporary!(__tmp_37 = Rc::new(RefCell::new(i32::format_into( field!(e, pos).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()  ).chars()); __s} } ) ;
return ;
;
} } ) ))); std_expected_double__ParseError_::transform_error_56_class__lambda_at_expected_values_cpp_69_35_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) }    });
            if {
                std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(r .as_pointer() ) , )
            } {
                {
                    {
                        let mut __tmp_38 = {
                            (  { std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(r .as_pointer() ) , ) }   ).as_pointer().read()
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_38));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                        });
                    }
                };
            } else {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  { std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(r .as_pointer() ) , ) }   ).as_pointer().upgrade().deref())  )));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                        });
                    }
                };
            }
        }
    }
    let fixed: Value<std_expected_double__int_> = Rc::new(RefCell::new({
        temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<FnPtr<fn(LvalueRef<Const<ParseError >>,) -> std_expected_double__int_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = temporary!(__tmp_39, {
                temporary!(
                    __tmp_40 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                number_207(
                    __tmp_39.as_pointer(),
                    LvalueRef::bind(__tmp_40.as_pointer()),
                )
            });
            temporary!(
                __tmp_41 = Rc::new(RefCell::new(FnPtr::<
                    fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_,
                >::new(
                    |e: LvalueRef<Const<ParseError>>| -> std_expected_double__int_ {
                        {
                            let e = e.const_cast();
                            return {
                                temporary!(__tmp_42: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __v: Value<std_expected_double__int_> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    std_expected_double__int_::constructor_7_2(
                                        __v.as_pointer(),
                                        RvalueRef::bind(temporary!(
                                            __tmp_42 = Rc::new(RefCell::new(
                                                (field!(e, pos).read() as f64) + 0.5_f64
                                            ))
                                        )),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            };
                        }
                    }
                )))
            );
            std_expected_double__ParseError_::or_else_54_class__lambda_at_expected_values_cpp_78_7_(
                RvalueRef::bind(__object),
                RvalueRef::bind(__tmp_41.as_pointer()),
            )
        }
    }));
    {
        {
            let mut __tmp_43 = {
                ({ std_expected_double__int_::value_34(LvalueRef::bind(fixed.as_pointer())) })
                    .as_pointer()
                    .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_43));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
            });
        }
    };
    object!(
        p,
        std_expected_std_unique_ptr_int__std_default_delete_int____int_,
        |p| {
            temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::constructor_7_1(
                p.clone(),
                RvalueRef::bind(temporary!(__tmp_44, {
                    temporary!(__tmp_45 = Rc::new(RefCell::new(4)));
                    make_unique_205(
                        __tmp_44.as_pointer(),
                        RvalueRef::bind(__tmp_45.as_pointer()),
                    )
                })),
            )
        }
    );
    object!(
        q,
        std_expected_std_unique_ptr_int__std_default_delete_int____int_::constructor_4(
            RvalueRef::bind(p.as_pointer())
        )
    );
    {
        match (
            {
                {
                    let mut __tmp_47 = {
                        (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((  { std_expected_std_unique_ptr_int__std_default_delete_int____int_ :: operator_deref_28 ( LvalueRef::bind(q .as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer().read()
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_47));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                    });
                    libcc2rs::cout()
                }
            },
            {
                {
                    operator_eq_204 ( LvalueRef ::bind ( (  { std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_34 ( LvalueRef::bind(p .as_pointer() ) , ) }   ).as_pointer() ) , Ptr::<()>::null().to_any() , )
                }
            },
        ) {
            (__tmp_46, mut __tmp_48) => {
                __tmp_46.with_mut(|__v: &mut Stream| __v.put(__tmp_48));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
            });
        }
    };
    object!(
        taken,
        std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
            ({
                std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_36(
                    RvalueRef::bind(q.as_pointer()),
                )
            })
            .as_pointer()
        ))
    );
    {
        {
            let mut __tmp_49 = {
                ({
                    std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                        taken.as_pointer(),
                    ))
                })
                .as_pointer()
                .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_49));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
            });
        }
    };
    object!(v, std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1());
    {
        let mut __tmp_50 = {
            {
                std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(v .as_pointer() ) , )
            }
        };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_50));
    };
    {
        temporary!(__tmp_51: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_51,
                std_unexpected_const_char_ptr_::constructor_3_2(
                    __tmp_51.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"oops")
                )
            );
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_18_const_char_ptr ( LvalueRef::bind(v .as_pointer() ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match ({
                let mut __tmp_54 = {
                    {
                        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(v .as_pointer() ) , )
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_54));
                libcc2rs::cout()
            },)
            {
                (__tmp_53,) => {
                    __tmp_53.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  { std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_27 ( LvalueRef::bind(v .as_pointer() ) , ) }   ).as_pointer().upgrade().deref())  )));
                    (__tmp_53).clone()
                }
            },
            {
                {
                    temporary!(__tmp_56, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__tmp_56.as_pointer(), RvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"oops" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))) )) );
                    operator_eq_201(
                        LvalueRef::bind(v.as_pointer()),
                        LvalueRef::bind(__tmp_56.as_pointer()),
                    )
                }
            },
        ) {
            (__tmp_52, mut __tmp_55) => {
                __tmp_52.with_mut(|__v: &mut Stream| __v.put(__tmp_55));
            }
        }
    };
    {
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace ( LvalueRef::bind(v .as_pointer() ) , )
    };
    {
        {
            let mut __tmp_58 = {
                {
                    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(v .as_pointer() ) , )
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_58));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
            });
        }
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        w,
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |w| {
            temporary!(__tmp_60: Value<FnPtr<fn(Ptr< std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_59: Value<std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<FnPtr<fn(i32 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = temporary!(__tmp_59, {
                    let __object = v.as_pointer();
                    temporary!(__tmp_60 = Rc::new(RefCell::new(lambda! ( { let calls : Ptr< i32 > = calls .as_pointer() ;
} , | __return: Ptr< std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , | { calls .with_mut(|__v| { __v. prefix_inc (); }) ;
{ temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7_2(__return.clone(), RvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(9 ))) )) } ;
return ;
;
} ) )));
                    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::and_then_32_class__lambda_at_expected_values_cpp_95_23_ ( LvalueRef::bind(__object) , __tmp_59.as_pointer() , RvalueRef ::bind ( __tmp_60.as_pointer() ) , )
                });
                temporary!(
                    __tmp_62 = Rc::new(RefCell::new(lambda!(
                        {
                            let calls: Ptr<i32> = calls.as_pointer();
                        },
                        |mut x: i32| {
                            {
                                calls.with_mut(|__v| *__v = *__v + x)
                            };
                        }
                    )))
                );
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::transform_55_class__lambda_at_expected_values_cpp_98_26_ ( RvalueRef::bind(__object) , w.clone() , RvalueRef ::bind ( __tmp_62.as_pointer() ) , )
            }
        }
    );
    {
        {
            {
                let mut __tmp_63 = {
                    {
                        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(w .as_pointer() ) , )
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_63));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put({ *calls.borrow() }));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
            });
        }
    };
    object!(
        widened,
        std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |widened| {
            temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<std_expected_int__const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened.clone(), RvalueRef::bind(temporary!(__tmp_64, std_expected_int__const_char_ptr_::constructor_7_1(__tmp_64.as_pointer(), RvalueRef::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(5 ))) )) ) ))
        }
    );
    object!(
        widened2,
        std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |widened2| {
            temporary!(__tmp_66: Value<std_expected_int__const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened2.clone(), RvalueRef::bind(temporary!(__tmp_66, std_expected_int__const_char_ptr_::constructor_12_2(__tmp_66.as_pointer(), unexpect_20 .with(|rc| *rc.borrow()) , Ptr::<i8 >::from_string_literal(b"e" ) ) ) ))
        }
    );
    {
        temporary!(__tmp_71: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_70 = {
                                {
                                    temporary!(__tmp_71 = Rc::new(RefCell::new(5_i64)));
                                    operator_eq_200(
                                        LvalueRef::bind(widened.as_pointer()),
                                        LvalueRef::bind(__tmp_71.as_pointer()),
                                    )
                                }
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_70));
                            libcc2rs::cout()
                        },
                        {
                            {
                                operator_eq_199(
                                    LvalueRef::bind(widened.as_pointer()),
                                    LvalueRef::bind(widened2.as_pointer()),
                                )
                            }
                        },
                    ) {
                        (__tmp_69, mut __tmp_72) => {
                            __tmp_69.with_mut(|__v: &mut Stream| __v.put(__tmp_72));
                            (__tmp_69).clone()
                        }
                    },
                    {
                        {
                            temporary!(__tmp_74, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__tmp_74.as_pointer(), RvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"e" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))) )) );
                            operator_eq_202(
                                LvalueRef::bind(widened2.as_pointer()),
                                LvalueRef::bind(__tmp_74.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_68, mut __tmp_73) => {
                        __tmp_68.with_mut(|__v: &mut Stream| __v.put(__tmp_73));
                        (__tmp_68).clone()
                    }
                },
                {
                    !({
                        temporary!(__tmp_77 = Rc::new(RefCell::new(6_i64)));
                        operator_eq_200(
                            LvalueRef::bind(widened.as_pointer()),
                            LvalueRef::bind(__tmp_77.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_67, mut __tmp_76) => {
                    __tmp_67.with_mut(|__v: &mut Stream| __v.put(__tmp_76));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                });
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St19bad_expected_accessI10ParseErrorE"], || {
        {
            temporary!(__tmp_79: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_expected_double__ParseError_::value_36(RvalueRef::bind(temporary!(__tmp_78, {
                    temporary!(
                        __tmp_79 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"w")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    number_207(
                        __tmp_78.as_pointer(),
                        LvalueRef::bind(__tmp_79.as_pointer()),
                    )
                })))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_expected_access_ParseError_>>(
                "St19bad_expected_accessI10ParseErrorE",
            ) {
                let e: Ptr<std_bad_expected_access_ParseError_> = (__thrown).clone();
                {
                    match (
                        {
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(
                                        &(*({
                                            std_bad_expected_access_ParseError_::error_3(
                                                LvalueRef::bind((e).clone()),
                                            )
                                        })
                                        .const_cast()
                                        .upgrade()
                                        .deref())
                                        .what,
                                    ))
                                });
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"|")))
                                });
                                libcc2rs::cout()
                            }
                        },
                        {
                            {
                                std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                    field_ptr!(e, __base),
                                ))
                            }
                        },
                    ) {
                        (__tmp_80, mut __tmp_81) => {
                            __tmp_80.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_81)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                        });
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St19bad_expected_accessIvE"], || {
        {
            temporary!(__tmp_83: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_82: Value<std_expected_void__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_expected_void__int_::value_25(RvalueRef::bind(temporary!(
                    __tmp_82,
                    std_expected_void__int_::constructor_10_1(
                        __tmp_82.as_pointer(),
                        unexpect_20.with(|rc| *rc.borrow()),
                        RvalueRef::bind(temporary!(__tmp_83 = Rc::new(RefCell::new(3))))
                    )
                )))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_bad_expected_access_void_>>("St19bad_expected_accessIvE")
            {
                let e: Ptr<std_bad_expected_access_void_> = (__thrown).clone();
                {
                    {
                        let mut __tmp_84 = {
                            {
                                std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                    (e).clone(),
                                ))
                            }
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_84)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                        });
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(
        list,
        std_expected_std_vector_int__std_allocator_int____int_,
        |list| {
            temporary!(__tmp_86: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_85: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_std_vector_int__std_allocator_int____int_::constructor_11_1(
                list.clone(),
                in_place_0.with(|rc| *rc.borrow()),
                ParameterObject::bind(temporary!(
                    __tmp_85 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_86 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                            .decay(),
                        3
                    )))
                )),
            )
        }
    );
    {
        temporary!(__tmp_91: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_90: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    {
                        let mut __tmp_88 = {
                            ( (  * ( { std_expected_std_vector_int__std_allocator_int____int_ :: operator_arrow_26 ( LvalueRef::bind(list .as_pointer() ) , ) } ) .upgrade().deref()   ).size() ) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_88));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ")))
                        });
                        libcc2rs::cout()
                    }
                },
                {
                    ( *temporary!(__tmp_90,   { temporary!(__tmp_91, CxxVector::construct( __tmp_91.as_pointer() , ()) ); std_expected_std_vector_int__std_allocator_int____int_::value_or_41_class_std_vector_int_ ( LvalueRef::bind(list .as_pointer() ) , __tmp_90.as_pointer() , RvalueRef ::bind ( __tmp_91.as_pointer() ) , ) }   ) .upgrade().deref()  ).back() .read()
                },
            ) {
                (__tmp_87, mut __tmp_89) => {
                    __tmp_87.with_mut(|__v: &mut Stream| __v.put(__tmp_89));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                });
            }
        }
    };
    object!(flag, std_expected_bool__int_, |flag| {
        temporary!(__tmp_92: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_bool__int_::constructor_7_1(
            flag.clone(),
            RvalueRef::bind(temporary!(__tmp_92 = Rc::new(RefCell::new(false)))),
        )
    });
    {
        match (
            {
                let mut __tmp_94 =
                    { { std_expected_bool__int_::has_value(LvalueRef::bind(flag.as_pointer())) } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_94));
                libcc2rs::cout()
            },
            {
                ({ std_expected_bool__int_::operator_deref_28(LvalueRef::bind(flag.as_pointer())) })
                    .as_pointer()
                    .read()
            },
        ) {
            (__tmp_93, mut __tmp_95) => {
                __tmp_93.with_mut(|__v: &mut Stream| __v.put(__tmp_95));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
            });
        }
    };
    0
}
pub fn raw_address_210(object: LvalueRef<Noisy>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_211(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_212(object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_213(object: LvalueRef<i32>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_214(object: LvalueRef<i64>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_2(mut location: Ptr<Noisy>, args: RvalueRef<Noisy>) -> Ptr<Noisy> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_210(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Noisy>();
            Noisy::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_4(mut location: Ptr<Vec<i8>>, args: RvalueRef<Vec<i8>>) -> Ptr<Vec<i8>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_211(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_6(
    mut location: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_212(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_unique_ptr_int__std_default_delete_int__>();
            std_unique_ptr_int__std_default_delete_int__::constructor_6(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_8(mut location: Ptr<i32>, args: RvalueRef<i32>) -> Ptr<i32> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_213(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<i32>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_10(mut location: Ptr<Vec<i8>>, args: RvalueRef<Ptr<i8>>) -> Ptr<Vec<i8>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_211(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args.read()).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_12(mut location: Ptr<i64>, args: RvalueRef<i32>) -> Ptr<i64> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_214(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<i64>();
            (__p.clone()).write((args.read()) as i64);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn throwing_allocator_allocate_215(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                std_bad_array_new_length::constructor_1(__p.clone());
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_216()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_invalid_argument_217(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_invalid_argument as ZeroInitialization>::zero_init());
            std_invalid_argument::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::invalid_argument",
        [
            ("St16invalid_argument", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_out_of_range_218(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
            std_out_of_range::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_alloc_216() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
            std_bad_alloc::constructor_1(__p.clone());
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn stod_208(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod((begin).clone(), after.as_pointer());
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        {
            throwing___throw_invalid_argument_217(Ptr::<i8>::from_string_literal(b"stod"))
        };
    }
    if (libcc2rs::cpp2rust_errno().read()) == libc::ERANGE {
        {
            throwing___throw_out_of_range_218(Ptr::<i8>::from_string_literal(b"stod"))
        };
    }
    let __rhs = saved;
    libcc2rs::cpp2rust_errno().write(__rhs);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value;
}
impl Constructor<(RvalueRef<Self>,)> for Noisy {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Noisy::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl MoveAssignable
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_double__ParseError_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__ParseError_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_double__ParseError_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__ParseError_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_unique_ptr_int__std_default_delete_int____int_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_std_vector_int__std_allocator_int____int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_vector_int__std_allocator_int____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_expected_std_vector_int__std_allocator_int____int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_vector_int__std_allocator_int____int_::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = trivial__22.with(|_| ());
    let _ = copies__25.with(|_| ());
    let _ = moves__28.with(|_| ());
    let _ = copy_assigns__31.with(|_| ());
    let _ = move_assigns__36.with(|_| ());
    let _ = trivial__40.with(|_| ());
    let _ = copies__43.with(|_| ());
    let _ = moves__46.with(|_| ());
    let _ = copy_assigns__49.with(|_| ());
    let _ = move_assigns__54.with(|_| ());
    let _ = trivial__58.with(|_| ());
    let _ = copies__59.with(|_| ());
    let _ = moves__60.with(|_| ());
    let _ = copy_assigns__61.with(|_| ());
    let _ = move_assigns__62.with(|_| ());
    let _ = trivial__64.with(|_| ());
    let _ = copies__66.with(|_| ());
    let _ = moves__68.with(|_| ());
    let _ = copy_assigns__70.with(|_| ());
    let _ = move_assigns__73.with(|_| ());
    let _ = trivial__76.with(|_| ());
    let _ = copies__78.with(|_| ());
    let _ = moves__80.with(|_| ());
    let _ = copy_assigns__82.with(|_| ());
    let _ = move_assigns__85.with(|_| ());
    let _ = trivial__88.with(|_| ());
    let _ = copy_assigns__89.with(|_| ());
    let _ = move_assigns__90.with(|_| ());
    let _ = trivial__92.with(|_| ());
    let _ = copies__93.with(|_| ());
    let _ = moves__94.with(|_| ());
    let _ = copy_assigns__95.with(|_| ());
    let _ = move_assigns__96.with(|_| ());
    let _ = trivial__98.with(|_| ());
    let _ = copies__100.with(|_| ());
    let _ = moves__102.with(|_| ());
    let _ = copy_assigns__104.with(|_| ());
    let _ = move_assigns__107.with(|_| ());
    let _ = trivial__110.with(|_| ());
    let _ = copies__112.with(|_| ());
    let _ = moves__114.with(|_| ());
    let _ = copy_assigns__116.with(|_| ());
    let _ = move_assigns__119.with(|_| ());
    let _ = trivial__122.with(|_| ());
    let _ = copy_assigns__123.with(|_| ());
    let _ = move_assigns__124.with(|_| ());
    let _ = trivial__126.with(|_| ());
    let _ = copies__128.with(|_| ());
    let _ = moves__130.with(|_| ());
    let _ = copy_assigns__132.with(|_| ());
    let _ = move_assigns__135.with(|_| ());
    let _ = trivial__138.with(|_| ());
    let _ = copies__140.with(|_| ());
    let _ = moves__142.with(|_| ());
    let _ = copy_assigns__144.with(|_| ());
    let _ = move_assigns__147.with(|_| ());
    let _ = unexpect_20.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_23.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_24.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_41.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_42.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_65.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_77.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_111.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_99.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_127.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_139.with(|_| ());
}
