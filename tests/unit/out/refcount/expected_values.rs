extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(
    __return: Ptr<std_expected_double__ParseError_>,
    f: RvalueRef<FnPtr<fn(Ptr<std_expected_double__ParseError_>, f64)>>,
    args: RvalueRef<f64>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), (args.read())) });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(f: RvalueRef<FnPtr<fn(f64) -> f64>>, args: RvalueRef<f64>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(
    __return: Ptr<Vec<i8>>,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<ParseError>)>>,
    args: RvalueRef<ParseError>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            temporary!(__tmp_0: Value<ParseError > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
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
            })
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(
    __return: Ptr<std_expected_double__int_>,
    f: RvalueRef<FnPtr<fn(Ptr<std_expected_double__int_>, LvalueRef<Const<ParseError>>)>>,
    args: RvalueRef<ParseError>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), LvalueRef::bind((args).clone()))
        });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(
    __return: Ptr<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    f: RvalueRef<FnPtr<fn(Ptr< std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)> >,
) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call(__return.clone()) });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(f: RvalueRef<FnPtr<fn(i32)>>, args: RvalueRef<i32>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
        return;
    }
}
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn constructor_4_2(this: Ptr<Self>, _a0: Tag<()>, args_1: RvalueRef<i32>, args_2: Ptr<i8>) {
        let args_1 = args_1.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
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
        field!(this, value_).write(Ptr::<Noisy>::null());
        field!(this, error_).write(Ptr::alloc({
            let mut __bytes =
                (({ std_unexpected_const_char_ptr_::error_11(RvalueRef::bind((other).clone())) })
                    .as_pointer()
                    .read())
                .to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
    }
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_2(this: Ptr<Self>, _a0: Tag<()>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({ let __p = Ptr::alloc(<Noisy  as ZeroInitialization>::zero_init()); { temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Noisy::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) )))) ) } ;
__p } );
        field!(this, error_).write(Ptr::<Vec<i8>>::null());
    }
}
libcc2rs::shared_static!(
    static copies__6: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__9: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__12: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__17: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Noisy>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Vec<i8>>,
}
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
        if (!((this.with(|__s| __s.value_.clone())).is_null()))
            && (!((other.with(|__s| __s.value_.clone())).is_null()))
        {
            swap(
                (this.with(|__s| __s.value_.clone())).bind_lvalue(),
                (other.with(|__s| __s.value_.clone())).bind_lvalue(),
            );
        } else if (!((this.with(|__s| __s.error_.clone())).is_null()))
            && (!((other.with(|__s| __s.error_.clone())).is_null()))
        {
            swap(
                (this.with(|__s| __s.error_.clone())).bind_lvalue(),
                (other.with(|__s| __s.error_.clone())).bind_lvalue(),
            );
        } else if (this.with(|__s| __s.value_.clone())).is_null() {
            ({
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind((other ).clone()) , LvalueRef ::bind ( (this ).clone() ) , )
            });
        } else {
            let error: Value<Vec<i8>> = Rc::new(RefCell::new(
                other
                    .with(|__s| __s.error_.clone())
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            ));
            let _dtor_error = DestroyGuard::new(&error);
            {
                let __p = other.with(|__s| __s.error_.clone());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            field!(other, error_).write(Ptr::<Vec<i8>>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Noisy as ZeroInitialization>::zero_init());
                    Noisy::constructor_3(
                        __p.clone(),
                        RvalueRef::bind(this.with(|__s| __s.value_.clone())),
                    );
                    __p
                };
                field!(other, value_).write(__rhs);
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    field!(other, error_).write({ Ptr::alloc((*error.borrow_mut()).take_chars()) });
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                let __p = this.with(|__s| __s.value_.clone());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            field!(this, value_).write(Ptr::<Noisy>::null());
            field!(this, error_).write({ Ptr::alloc((*error.borrow_mut()).take_chars()) });
        }
    }
    pub fn operator_arrow_27(this: LvalueRef<Self>) -> Ptr<Noisy> {
        let this = this.as_pointer();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn operator_deref_29(this: LvalueRef<Self>) -> LvalueRef<Noisy> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn error_39(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
    pub fn operator_assign_20_struct_Noisy(
        this: LvalueRef<Self>,
        value: RvalueRef<Noisy>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_63_struct_Noisy ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_22_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_64_const_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) } ) ).as_pointer() ) , )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn error_or_44_const_char__ref_arr5arr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        other: Ptr<i8>,
    ) {
        let this = this.const_cast();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            __return.write((*this.with(|__s| __s.error_.clone()).upgrade().deref()).clone());
            return;
        }
        __return.write({
            let mut __bytes = (other).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    fn assign_value_63_struct_Noisy_ref(this: LvalueRef<Self>, value: LvalueRef<Noisy>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = value);
            return;
        }
        ({
            cpp2rust_reinit_expected_20(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_value_63_struct_Noisy(this: LvalueRef<Self>, value: RvalueRef<Noisy>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = RvalueRef(value));
            return;
        }
        ({
            cpp2rust_reinit_expected_21(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                RvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_error_64_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            {
                this.with(|__s| __s.error_.clone())
                    .write(({ (*error.upgrade().deref()).clone() }));
            };
            return;
        }
        ({
            cpp2rust_reinit_expected_22(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind((error).clone()),
            )
        });
    }
    fn assign_error_64_const_char_ptr(this: LvalueRef<Self>, error: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            {
                let mut __tmp_2 = { (error.read()) };
                let __s = (__tmp_2).to_c_bytes();
                this.with(|__s| __s.error_.clone())
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
            return;
        }
        ({
            cpp2rust_reinit_expected_23(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                RvalueRef::bind((error).clone()),
            )
        });
    }
}
impl Destructible
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        {
            let __p = this.with(|__s| __s.error_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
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
        if (this == (other)) {
            return LvalueRef::bind((this).clone());
        }
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            ({
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_63_struct_Noisy_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( other.with(|__s| __s . value_ .clone()) ) , )
            });
        } else {
            ({
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_64_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( other.with(|__s| __s . error_ .clone()) ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_expected_double__ParseError_ {
    pub fn constructor_7_1(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
        field!(this, error_).write(Ptr::<ParseError>::null());
    }
}
impl std_expected_double__ParseError_ {
    pub fn constructor_9_2(this: Ptr<Self>, other: RvalueRef<std_unexpected_ParseError_>) {
        let other = other.as_pointer();
        field!(this, value_).write(Ptr::<f64>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<ParseError as ZeroInitialization>::zero_init());
            ParseError::constructor_3(
                __p.clone(),
                RvalueRef::bind(
                    ({ std_unexpected_ParseError_::error_11(RvalueRef::bind((other).clone())) })
                        .as_pointer(),
                ),
            );
            __p
        });
    }
}
impl std_expected_double__ParseError_ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<ParseError>) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<f64>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<ParseError as ZeroInitialization>::zero_init());
            ParseError::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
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
        field!(this, value_).write(Ptr::alloc(
            ({
                __invoke_1(
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            }),
        ));
        field!(this, error_).write(Ptr::<ParseError>::null());
    }
}
libcc2rs::shared_static!(
    static copies__24: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__27: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__30: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__35: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_double__ParseError_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<f64>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<ParseError>,
}
impl std_expected_double__ParseError_ {
    pub fn value_37(this: RvalueRef<Self>) -> RvalueRef<f64> {
        let this = this.as_pointer();
        if (this.with(|__s| __s.value_.clone())).is_null() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_ParseError_ as ZeroInitialization>::zero_init(),
                    );
                    {
                        temporary!(__tmp_3: Value<ParseError > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_bad_expected_access_ParseError_::constructor_1(
                            __p.clone(),
                            ParameterObject::bind(temporary!(
                                __tmp_3,
                                ParseError::constructor_3(
                                    __tmp_3.as_pointer(),
                                    RvalueRef::bind(this.with(|__s| __s.error_.clone()))
                                )
                            )),
                        )
                    };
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
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return RvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn and_then_54_class__lambda_at_expected_values_cpp_67_28_(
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
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            ({
                __invoke_0(
                    __return.clone(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind(this.with(|__s| __s.value_.clone())),
                )
            });
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return.clone(),
            unexpect_38.with(|rc| *rc.borrow()),
            RvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    pub fn or_else_55_class__lambda_at_expected_values_cpp_78_7_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_double__int_>,
        f: RvalueRef<FnPtr<fn(Ptr<std_expected_double__int_>, LvalueRef<Const<ParseError>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::value_type, T>"
        );;
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_double__int_::constructor_10_1(
                __return.clone(),
                Tag::new(),
                RvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        ({
            __invoke_3(
                __return.clone(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(this.with(|__s| __s.error_.clone())),
            )
        });
        return;
    }
    pub fn transform_56_class__lambda_at_expected_values_cpp_68_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_double__ParseError_>,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_double__ParseError_::constructor_14_4(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return.clone(),
            unexpect_38.with(|rc| *rc.borrow()),
            RvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    pub fn transform_error_57_class__lambda_at_expected_values_cpp_69_35_(
        this: RvalueRef<Self>,
        __return: Ptr< std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<ParseError>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return.clone(), Tag::new() , RvalueRef::bind(this .with(|__s| __s . value_ .clone()) )) ;
            return;
        }
        std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_15_2(__return.clone(), <std_cpp2rust_invoke_error_t >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind(this .with(|__s| __s . error_ .clone()) )) ;
        return;
    }
}
impl Destructible for std_expected_double__ParseError_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        {
            let __p = this.with(|__s| __s.error_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_1(this: Ptr<Self>, _a0: Tag<()>, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write(Ptr::alloc((args.read())));
        field!(this, error_).write(Ptr::<Vec<i8>>::null());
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
        field!(this, value_).write(Ptr::<f64>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Vec<i8> as ZeroInitialization>::zero_init());
            ({
                __invoke_2(
                    __p.clone(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((error).clone()),
                )
            });
            __p
        });
    }
}
libcc2rs::shared_static!(
    static copies__39: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__40: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__41: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__42: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<f64>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Vec<i8>>,
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_deref_29(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn error_39(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
}
impl Destructible
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        {
            let __p = this.with(|__s| __s.error_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std_expected_double__int_ {
    pub fn constructor_7_2(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
        field!(this, error_).write(Ptr::<i32>::null());
    }
}
impl std_expected_double__int_ {
    pub fn constructor_10_1(this: Ptr<Self>, _a0: Tag<()>, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write(Ptr::alloc((args.read())));
        field!(this, error_).write(Ptr::<i32>::null());
    }
}
libcc2rs::shared_static!(
    static copies__43: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__45: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__47: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__50: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_double__int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<f64>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<i32>,
}
impl std_expected_double__int_ {
    pub fn value_35(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        if (this.with(|__s| __s.value_.clone())).is_null() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        (this.with(|__s| __s.error_.clone()).read()),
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
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
}
impl Destructible for std_expected_double__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        this.with(|__s| __s.error_.clone()).delete();
    }
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_pointer();
        field!(this, value_).write({
            let __p = Ptr::alloc(
                <std_unique_ptr_int__std_default_delete_int__ as ZeroInitialization>::zero_init(),
            );
            std_unique_ptr_int__std_default_delete_int__::constructor_6(
                __p.clone(),
                RvalueRef::bind((value).clone()),
            );
            __p
        });
        field!(this, error_).write(Ptr::<i32>::null());
    }
}
libcc2rs::shared_static!(
    static copies__52: Value<bool> = Rc::new(RefCell::new((false) && (true)));
);
libcc2rs::shared_static!(
    static moves__54: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__56: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__59: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<i32>,
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_expected_std_unique_ptr_int__std_default_delete_int____int_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, value_).write(Ptr::<std_unique_ptr_int__std_default_delete_int__>::null());
        field!(this, error_).write(Ptr::<i32>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            let __rhs = {
                let __p = Ptr::alloc(
                    <std_unique_ptr_int__std_default_delete_int__ as ZeroInitialization>::zero_init(
                    ),
                );
                std_unique_ptr_int__std_default_delete_int__::constructor_6(
                    __p.clone(),
                    RvalueRef::bind(other.with(|__s| __s.value_.clone())),
                );
                __p
            };
            field!(this, value_).write(__rhs);
        } else {
            field!(this, error_).write(Ptr::alloc((other.with(|__s| __s.error_.clone()).read())));
        }
    }
    pub fn operator_deref_29(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn value_35(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        if (this.with(|__s| __s.value_.clone())).is_null() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        (this.with(|__s| __s.error_.clone()).read()),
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
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn value_37(
        this: RvalueRef<Self>,
    ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        if (this.with(|__s| __s.value_.clone())).is_null() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        (this.with(|__s| __s.error_.clone()).read()),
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
        return RvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
}
impl Destructible for std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        this.with(|__s| __s.error_.clone()).delete();
    }
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, error_).write(Ptr::alloc(
            args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        ));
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
        field!(this, error_).write(Ptr::<Vec<i8>>::null());
        ({
            __invoke_5(
                RvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
}
libcc2rs::shared_static!(
    static copy_assigns__61: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static move_assigns__62: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    error_: Ptr<Vec<i8>>,
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn emplace(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.error_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        field!(this, error_).write(Ptr::<Vec<i8>>::null());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.error_.clone())).is_null();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.error_.clone())).is_null();
    }
    pub fn error_27(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
    pub fn error_28(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
    pub fn operator_assign_19_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_49_const_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) } ) ).as_pointer() ) , )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn and_then_33_class__lambda_at_expected_values_cpp_95_23_(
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
        if (this.with(|__s| __s.error_.clone())).is_null() {
            ({ __invoke_4(__return.clone(), RvalueRef::bind((f).clone())) });
            return;
        }
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_1(__return.clone(), unexpect_38 .with(|rc| *rc.borrow()) , LvalueRef::bind(this .with(|__s| __s . error_ .clone()) )) ;
        return;
    }
    fn assign_error_49_const_char_ptr(this: LvalueRef<Self>, error: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            {
                let mut __tmp_4 = { (error.read()) };
                let __s = (__tmp_4).to_c_bytes();
                this.with(|__s| __s.error_.clone())
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
        } else {
            field!(this, error_).write(Ptr::alloc({
                let mut __bytes = (error.read()).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
        }
    }
}
impl Destructible
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.error_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                error_: Ptr::<Vec<i8>>::null(),
            }
        }
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_7_2(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
        field!(this, error_).write(Ptr::<Vec<i8>>::null());
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_12_1(this: Ptr<Self>, mut _a0: std_unexpect_t, args: LvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<i32>::null());
        field!(this, error_).write(Ptr::alloc((*args.upgrade().deref()).clone()));
    }
}
libcc2rs::shared_static!(
    static copies__63: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__64: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__65: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__66: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Vec<i8>>,
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn transform_56_class__lambda_at_expected_values_cpp_98_26_(
        this: RvalueRef<Self>,
        __return: Ptr<
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        f: RvalueRef<FnPtr<fn(i32)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_2(__return.clone(), <std_cpp2rust_invoke_value_t >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind(this .with(|__s| __s . value_ .clone()) )) ;
            return;
        }
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return.clone(), unexpect_38 .with(|rc| *rc.borrow()) , RvalueRef::bind(this .with(|__s| __s . error_ .clone()) )) ;
        return;
    }
}
impl Destructible
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        {
            let __p = this.with(|__s| __s.error_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_1(this: Ptr<Self>, other: RvalueRef<std_expected_int__const_char_ptr_>) {
        let other = other.as_pointer();
        field!(this, value_).write(Ptr::<i64>::null());
        field!(this, error_).write(Ptr::<Vec<i8>>::null());
        if ({ std_expected_int__const_char_ptr_::has_value(LvalueRef::bind((other).clone())) }) {
            let __rhs = Ptr::alloc(
                ((({
                    std_expected_int__const_char_ptr_::operator_deref_31(RvalueRef::bind(
                        (other).clone(),
                    ))
                })
                .as_pointer()
                .read()) as i64),
            );
            field!(this, value_).write(__rhs);
        } else {
            let __rhs = Ptr::alloc({
                let mut __bytes = (({
                    std_expected_int__const_char_ptr_::error_41(RvalueRef::bind((other).clone()))
                })
                .as_pointer()
                .read())
                .to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            field!(this, error_).write(__rhs);
        }
    }
}
libcc2rs::shared_static!(
    static copies__67: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__69: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__71: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__74: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i64>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Vec<i8>>,
}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_deref_28(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
}
impl Destructible
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        {
            let __p = this.with(|__s| __s.error_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std_expected_int__const_char_ptr_ {
    pub fn constructor_7_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
        field!(this, error_).write(Ptr::<Ptr<i8>>::null());
    }
}
impl std_expected_int__const_char_ptr_ {
    pub fn constructor_12_2(this: Ptr<Self>, mut _a0: std_unexpect_t, args: Ptr<i8>) {
        field!(this, value_).write(Ptr::<i32>::null());
        field!(this, error_).write(Ptr::alloc(args));
    }
}
libcc2rs::shared_static!(
    static copies__76: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__78: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__80: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__83: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_int__const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Ptr<i8>>,
}
impl std_expected_int__const_char_ptr_ {
    pub fn operator_deref_31(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_pointer();
        return RvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn error_41(this: RvalueRef<Self>) -> RvalueRef<Ptr<i8>> {
        let this = this.as_pointer();
        return RvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
}
impl Destructible for std_expected_int__const_char_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        this.with(|__s| __s.error_.clone()).delete();
    }
}
impl std_expected_void__int_ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, error_).write(Ptr::alloc((args.read())));
    }
}
libcc2rs::shared_static!(
    static copy_assigns__85: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static move_assigns__86: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_expected_void__int_ {
    #[offset(0)]
    #[byte_size(8)]
    error_: Ptr<i32>,
}
impl std_expected_void__int_ {
    pub fn value_26(this: RvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_bad_expected_access_int_ as ZeroInitialization>::zero_init(),
                    );
                    std_bad_expected_access_int_::constructor_1(
                        __p.clone(),
                        (this.with(|__s| __s.error_.clone()).read()),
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
impl Destructible for std_expected_void__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.error_.clone()).delete();
    }
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub fn constructor_11_1(
        this: Ptr<Self>,
        _a0: Tag<()>,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = list.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<CxxVector<i32> as ZeroInitialization>::zero_init());
            CxxVector::construct(
                (__p.clone()),
                (
                    ((Rc::new(RefCell::new((*list.upgrade().deref()).clone()))).as_pointer())
                        .bind_parameter_object(),
                ),
            );
            __p
        });
        field!(this, error_).write(Ptr::<i32>::null());
    }
}
libcc2rs::shared_static!(
    static copies__87: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__89: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__91: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__94: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_std_vector_int__std_allocator_int____int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<CxxVector<i32>>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<i32>,
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub fn operator_arrow_27(this: LvalueRef<Self>) -> Ptr<CxxVector<i32>> {
        let this = this.as_pointer();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn value_or_42_class_std_vector_int_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<CxxVector<i32>>,
        other: RvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let other = other.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            CxxVector::construct(
                (__return.clone()),
                ((this.with(|__s| __s.value_.clone())).bind_lvalue_const(),),
            );
            return;
        }
        CxxVector::construct((__return.clone()), (((other).clone()).bind_rvalue(),));
        return;
    }
}
impl Destructible for std_expected_std_vector_int__std_allocator_int____int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        this.with(|__s| __s.error_.clone()).delete();
    }
}
impl std_expected_bool__int_ {
    pub fn constructor_7_1(this: Ptr<Self>, value: RvalueRef<bool>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
        field!(this, error_).write(Ptr::<i32>::null());
    }
}
libcc2rs::shared_static!(
    static copies__96: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__98: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__100: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__103: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_bool__int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<bool>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<i32>,
}
impl std_expected_bool__int_ {
    pub fn operator_deref_29(this: LvalueRef<Self>) -> LvalueRef<bool> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
}
impl Destructible for std_expected_bool__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        this.with(|__s| __s.error_.clone()).delete();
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_bad_expected_access_void_ {
    fn upcast(__p: Ptr<std_bad_expected_access_void_>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_expected_access_void_> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_expected_access_void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_expected_access_void_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_expected_access_void_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
impl Upcast<std_bad_expected_access_void_> for std_bad_expected_access_ParseError_ {
    fn upcast(__p: Ptr<std_bad_expected_access_ParseError_>) -> Ptr<std_bad_expected_access_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_expected_access_ParseError_> for std_bad_expected_access_void_ {
    fn downcast(
        __p: Ptr<std_bad_expected_access_void_>,
    ) -> Ptr<std_bad_expected_access_ParseError_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_expected_access_ParseError_>(offset_of_field!(
                std_bad_expected_access_ParseError_,
                __base
            ))
        })
    }
}
impl Upcast<std_exception> for std_bad_expected_access_ParseError_ {
    fn upcast(__p: Ptr<std_bad_expected_access_ParseError_>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_bad_expected_access_ParseError_> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_expected_access_ParseError_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ))
            .derived_ptr::<std_bad_expected_access_ParseError_>(offset_of_field!(
                std_bad_expected_access_ParseError_,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_expected_access_ParseError_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_expected_access_ParseError_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        field!(this, error_).write(_a0.with(|__s| __s.error_.clone()));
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
impl Upcast<std_bad_expected_access_void_> for std_bad_expected_access_int_ {
    fn upcast(__p: Ptr<std_bad_expected_access_int_>) -> Ptr<std_bad_expected_access_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_expected_access_int_> for std_bad_expected_access_void_ {
    fn downcast(__p: Ptr<std_bad_expected_access_void_>) -> Ptr<std_bad_expected_access_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                std_bad_expected_access_int_,
                __base
            ))
        })
    }
}
impl Upcast<std_exception> for std_bad_expected_access_int_ {
    fn upcast(__p: Ptr<std_bad_expected_access_int_>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_bad_expected_access_int_> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_expected_access_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_expected_access_void_>(offset_of_field!(
                std_bad_expected_access_void_,
                __base
            ))
            .derived_ptr::<std_bad_expected_access_int_>(offset_of_field!(
                std_bad_expected_access_int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_expected_access_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_expected_access_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        field!(this, error_).write(_a0.with(|__s| __s.error_));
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unexpect_t {}
libcc2rs::shared_static!(
    pub static unexpect_38: Value<std_unexpect_t> =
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
pub struct std_cpp2rust_expected_unusable {}
impl std_cpp2rust_expected_unusable {}
pub fn cpp2rust_reinit_expected_20(
    to: LvalueRef<Ptr<Noisy>>,
    from: LvalueRef<Ptr<Vec<i8>>>,
    arg: LvalueRef<Noisy>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(object, Noisy::constructor_2(LvalueRef::bind((arg).clone())));
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Vec<i8>>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Noisy as ZeroInitialization>::zero_init());
                Noisy::constructor_3(__p.clone(), RvalueRef::bind(object.as_pointer()));
                __p
            };
            to.write(__rhs);
        }
    }
}
pub fn cpp2rust_reinit_expected_22(
    to: LvalueRef<Ptr<Vec<i8>>>,
    from: LvalueRef<Ptr<Noisy>>,
    arg: LvalueRef<Vec<i8>>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            let object: Value<Vec<i8>> = Rc::new(RefCell::new((*arg.upgrade().deref()).clone()));
            let _dtor_object = DestroyGuard::new(&object);
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Noisy>::null());
            to.write({ Ptr::alloc((*object.borrow_mut()).take_chars()) });
        }
    }
}
pub fn cpp2rust_reinit_expected_23(
    to: LvalueRef<Ptr<Vec<i8>>>,
    from: LvalueRef<Ptr<Noisy>>,
    arg: RvalueRef<Ptr<i8>>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            let object: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = (arg.read()).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_object = DestroyGuard::new(&object);
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Noisy>::null());
            to.write({ Ptr::alloc((*object.borrow_mut()).take_chars()) });
        }
    }
}
pub fn cpp2rust_reinit_expected_21(
    to: LvalueRef<Ptr<Noisy>>,
    from: LvalueRef<Ptr<Vec<i8>>>,
    arg: RvalueRef<Noisy>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            let __p = (from.read());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        from.write(Ptr::<Vec<i8>>::null());
        let __rhs = {
            let __p = Ptr::alloc(<Noisy as ZeroInitialization>::zero_init());
            Noisy::constructor_3(__p.clone(), RvalueRef::bind((arg).clone()));
            __p
        };
        to.write(__rhs);
    }
}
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
pub fn operator_eq_105(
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
    if ({
        (({
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , )
        }) as i32)
    } != {
        (({
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((b ).clone()) , )
        }) as i32)
    }) {
        return false;
    }
    return if ({
        std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , )
    }) {
        ({
            ((( { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast().read())
        } == {
            ((( { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind((b ).clone()) , ) } ) ).const_cast().read())
        })
    } else {
        (&(*(( { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast().upgrade().deref()) ) == (&(*(( { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind((b ).clone()) , ) } ) ).const_cast().upgrade().deref()) )
    };
}
pub fn operator_eq_106(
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
        ((( { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast().read())
    } == { (b.read()) });
}
pub fn operator_eq_107(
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
    return ( ! ( ( { std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , ) } ) ) ) && ( (&(*(( { std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_27 ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast().upgrade().deref()) ) == (&(*(( { std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind((b ).clone()) , ) } ) ).const_cast().upgrade().deref()) ) ) ;
}
pub fn operator_eq_108(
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
    return ( ! ( ( { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((a ).clone()) , ) } ) ) ) && ( (&(*(( { std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast().upgrade().deref()) ) == (&(*(( { std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind((b ).clone()) , ) } ) ).const_cast().upgrade().deref()) ) ) ;
}
pub fn swap_109(
    a: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
    });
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
impl Upcast<std_logic_error> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_invalid_argument> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Upcast<std_exception> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_invalid_argument> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Polymorphic for std_invalid_argument {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_invalid_argument>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        std_logic_error::constructor_4(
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
        std_logic_error::constructor_5(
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
impl Upcast<std_logic_error> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Upcast<std_exception> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_out_of_range> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Polymorphic for std_out_of_range {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_out_of_range>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        std_logic_error::constructor_4(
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
        std_logic_error::constructor_5(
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
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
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
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return (p).clone();
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn operator_eq_110(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_111(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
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
                    let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*this.upgrade().deref()).n)))
                    });
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
                    let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*this.upgrade().deref()).n)))
                    });
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
                    let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*this.upgrade().deref()).n)))
                    });
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
                    let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*this.upgrade().deref()).n)))
                    });
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
pub fn make_112(
    __return: Ptr<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    mut i: i32,
) {
    if (i < 0) {
        {
            temporary!(__tmp_5: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(__return.clone(), RvalueRef::bind(temporary!(__tmp_5, std_unexpected_const_char_ptr_::constructor_3_1(__tmp_5.as_pointer(), Ptr::<i8 >::from_string_literal(b"negative" ) ) ) ))
        };
        return;
    }
    {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_2(__return.clone(), Tag::new() , RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new({let mut __s = (Ptr::<i8 >::from_string_literal(b"n" ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_7 = Rc::new(RefCell::new((i ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) )); __s} ))) ))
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
        return ({ this.with(|__s| __s.pos) } == { _a0.with(|__s| __s.pos) })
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
pub fn number_113(__return: Ptr<std_expected_double__ParseError_>, s: LvalueRef<Const<Vec<i8>>>) {
    let s = s.const_cast();
    match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || {
        let n: Value<usize> = Rc::new(RefCell::new(0_usize));
        let d: Value<f64> = Rc::new(RefCell::new(
            ({ stod_114(LvalueRef::bind((s).clone()), (n.as_pointer())) }),
        ));
        if ({ (*n.borrow()) } != { ((*s.upgrade().deref()).len() - 1) }) {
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
                                Tag::new(),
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
pub fn divide_115(__return: Ptr<std_expected_double__ParseError_>, mut a: f64, mut b: f64) {
    if (b == 0_f64) {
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
            RvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new((a / b))))),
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
        object!(a, (std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), |a| ( { make_112 ( a.clone() , 1 , ) } ) );
        object!(b, (std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), |b| ( { make_112 ( b.clone() , - 1_i32 , ) } ) );
        {
            match ({
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*( { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_27 ( LvalueRef::bind(a .as_pointer() ) , ) } ) .upgrade().deref()) . n ))));
                };
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                }
            },)
            {
                (__tmp_15,) => {
                    __tmp_15.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*(( { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_39 ( LvalueRef::bind(b .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ))));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        ({
            swap_109(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        });
        {
            match ({
                match (
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"| ")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        libcc2rs::cout()
                    },
                    {
                        ( { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_27 ( LvalueRef::bind(b .as_pointer() ) , ) } ) .with(|__s| __s . n .clone())
                    },
                ) {
                    (__tmp_17, mut __tmp_18) => {
                        __tmp_17
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_18))));
                    }
                };
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                }
            },)
            {
                (__tmp_16,) => {
                    __tmp_16.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*(( { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_39 ( LvalueRef::bind(a .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ))));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        assign!(a = b);
        {
            temporary!(__tmp_19: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_19,
                    std_unexpected_const_char_ptr_::constructor_3_2(
                        __tmp_19.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"gone")
                    )
                );
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_22_const_char_ptr ( LvalueRef::bind(b .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , )
            })
        };
        {
            match (
                {
                    match (
                        {
                            match (
                                {
                                    let __bytes =
                                        (Ptr::<i8>::from_string_literal(b"| ")).to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    libcc2rs::cout()
                                },
                                {
                                    (( { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_29 ( LvalueRef::bind(a .as_pointer() ) , ) } ) ).as_pointer().with(|__s| ( __s ) . n .clone())
                                },
                            ) {
                                (__tmp_22, mut __tmp_23) => {
                                    __tmp_22.with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&__tmp_23)))
                                    });
                                }
                            };
                            {
                                let __bytes =
                                    (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                libcc2rs::cout()
                            }
                        },
                        {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                ({
                                    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_44_const_char__ref_arr5arr ( LvalueRef::bind(b .as_pointer() ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"none" ) , )
                                });
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        },
                    ) {
                        (__tmp_21, mut __tmp_24) => {
                            __tmp_21.with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_24)))
                            });
                        }
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        libcc2rs::cout()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_44_const_char__ref_arr5arr ( LvalueRef::bind(a .as_pointer() ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"none" ) , )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_20, mut __tmp_25) => {
                    __tmp_20.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_25))));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        {
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<Noisy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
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
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_20_struct_Noisy ( LvalueRef::bind(a .as_pointer() ) , RvalueRef ::bind ( __tmp_26.as_pointer() ) , )
            })
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"| ")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        temporary!(__tmp_29: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_28: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_28 = Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_29 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"1.5"),
                        Ptr::<i8>::from_string_literal(b"2x"),
                        Ptr::<i8>::from_string_literal(b"zz"),
                        Ptr::<i8>::from_string_literal(b"0"),
                    ])))
                )
                .decay()),
                4
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).begin() })));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).end() })));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = ((*__begin1.borrow()).read());
            object!(r, (std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), |r| { temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_32: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_34: Value<FnPtr<fn(Ptr< std_expected_double__ParseError_ > ,f64 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_31: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_35: Value<FnPtr<fn(f64 ,) -> f64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_30: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<ParseError >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { let __object = temporary!(__tmp_30, ( { let __object = temporary!(__tmp_31, ( { let __object = temporary!(__tmp_32, ( { temporary!(__tmp_33 = Rc::new(RefCell::new({let mut __bytes = (s ).to_c_bytes(); __bytes.push(0); __bytes} ))); number_113 ( __tmp_32.as_pointer() , LvalueRef ::bind ( __tmp_33.as_pointer() ) , ) } ) ); temporary!(__tmp_34 = Rc::new(RefCell::new(FnPtr::<fn(Ptr< std_expected_double__ParseError_ > ,f64 ,)>::new ( | __return: Ptr< std_expected_double__ParseError_ > , mut d : f64 , | { { ( { divide_115 ( __return.clone() , 3_f64 , d , ) } ) ;
return ;
;
} } ) ))); std_expected_double__ParseError_::and_then_54_class__lambda_at_expected_values_cpp_67_28_ ( RvalueRef::bind(__object) , __tmp_31.as_pointer() , RvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) ); temporary!(__tmp_35 = Rc::new(RefCell::new(FnPtr::<fn(f64 ,) -> f64 >::new ( | mut d : f64 , | -> f64 { { return ( d + 1_f64 ) ;
} } ) ))); std_expected_double__ParseError_::transform_56_class__lambda_at_expected_values_cpp_68_29_ ( RvalueRef::bind(__object) , __tmp_30.as_pointer() , RvalueRef ::bind ( __tmp_35.as_pointer() ) , ) } ) ); temporary!(__tmp_36 = Rc::new(RefCell::new(FnPtr::<fn(Ptr< Vec<i8> > ,ParameterObject<ParseError >,)>::new ( | __return: Ptr< Vec<i8> > , e : ParameterObject<ParseError > , | { { let e = e.as_pointer(); __return .write ( { temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = ({let mut r = (e.with(|__s| __s . what .clone()) ); r.pop(); (Ptr::<i8 >::from_string_literal(b"@" ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} ); __s.append_chars(((*temporary!(__tmp_37 = Rc::new(RefCell::new((e.with(|__s| __s . pos ) ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) ).chars()); __s} } ) ;
return ;
;
} } ) ))); std_expected_double__ParseError_::transform_error_57_class__lambda_at_expected_values_cpp_69_35_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) } )  });
            if ({
                std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(r .as_pointer() ) , )
            }) {
                {
                    {
                        let mut __tmp_38 = {
                            ((( { std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_29 ( LvalueRef::bind(r .as_pointer() ) , ) } ) ).as_pointer().read())
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_38)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
            } else {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*(( { std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_39 ( LvalueRef::bind(r .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ))));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
            }
        }
    }
    object!(fixed, (std_expected_double__int_), |fixed| {
        temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<FnPtr<fn(Ptr< std_expected_double__int_ > ,LvalueRef<Const<ParseError >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            let __object = temporary!(
                __tmp_39,
                ({
                    temporary!(
                        __tmp_40 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    number_113(
                        __tmp_39.as_pointer(),
                        LvalueRef::bind(__tmp_40.as_pointer()),
                    )
                })
            );
            temporary!(
                __tmp_41 = Rc::new(RefCell::new(FnPtr::<
                    fn(Ptr<std_expected_double__int_>, LvalueRef<Const<ParseError>>),
                >::new(
                    |__return: Ptr<std_expected_double__int_>, e: LvalueRef<Const<ParseError>>| {
                        {
                            let e = e.const_cast();
                            {
                                temporary!(__tmp_42: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                std_expected_double__int_::constructor_7_2(
                                    __return.clone(),
                                    RvalueRef::bind(temporary!(
                                        __tmp_42 = Rc::new(RefCell::new(
                                            ((e.with(|__s| __s.pos) as f64) + 0.5_f64)
                                        ))
                                    )),
                                )
                            };
                            return;
                        }
                    }
                )))
            );
            std_expected_double__ParseError_::or_else_55_class__lambda_at_expected_values_cpp_78_7_(
                RvalueRef::bind(__object),
                fixed.clone(),
                RvalueRef::bind(__tmp_41.as_pointer()),
            )
        })
    });
    {
        {
            let mut __tmp_43 = {
                (({ std_expected_double__int_::value_35(LvalueRef::bind(fixed.as_pointer())) })
                    .as_pointer()
                    .read())
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(
        p,
        (std_expected_std_unique_ptr_int__std_default_delete_int____int_),
        |p| {
            temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::constructor_7_1(
                p.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_44,
                    ({
                        temporary!(__tmp_45 = Rc::new(RefCell::new(4)));
                        make_unique_111(
                            __tmp_44.as_pointer(),
                            RvalueRef::bind(__tmp_45.as_pointer()),
                        )
                    })
                )),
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
                        ((( { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((( { std_expected_std_unique_ptr_int__std_default_delete_int____int_ :: operator_deref_29 ( LvalueRef::bind(q .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer().read())
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_47)));
                };
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                }
            },
            {
                ({
                    operator_eq_110 ( LvalueRef ::bind ( (( { std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_35 ( LvalueRef::bind(p .as_pointer() ) , ) } ) ).as_pointer() ) , Ptr::<()>::null().to_any() , )
                })
            },
        ) {
            (__tmp_46, mut __tmp_48) => {
                __tmp_46.with_mut(|__v: &mut Stream| __v.put((__tmp_48)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(
        taken,
        std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
            ({
                std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_37(
                    RvalueRef::bind(q.as_pointer()),
                )
            })
            .as_pointer()
        ))
    );
    {
        {
            let mut __tmp_49 = {
                (({
                    std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                        taken.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_49)));
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let v : Value<std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(<std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() )) ;
    let _dtor_v = DestroyGuard::new(&v);
    {
        let mut __tmp_50 = {
            ({
                std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(v .as_pointer() ) , )
            })
        };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_50)));
    };
    {
        temporary!(__tmp_51: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_51,
                std_unexpected_const_char_ptr_::constructor_3_2(
                    __tmp_51.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"oops")
                )
            );
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_const_char_ptr ( LvalueRef::bind(v .as_pointer() ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match ({
                let mut __tmp_54 = {
                    ({
                        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(v .as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_54)));
                libcc2rs::cout()
            },)
            {
                (__tmp_53,) => {
                    __tmp_53.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*(( { std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_28 ( LvalueRef::bind(v .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ))));
                    (__tmp_53).clone()
                }
            },
            {
                ({
                    temporary!(__tmp_56, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__tmp_56.as_pointer(), RvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"oops" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))) )) );
                    operator_eq_107(
                        LvalueRef::bind(v.as_pointer()),
                        LvalueRef::bind(__tmp_56.as_pointer()),
                    )
                })
            },
        ) {
            (__tmp_52, mut __tmp_55) => {
                __tmp_52.with_mut(|__v: &mut Stream| __v.put((__tmp_55)));
            }
        }
    };
    ({
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace ( LvalueRef::bind(v .as_pointer() ) , )
    });
    {
        {
            let mut __tmp_58 = {
                ({
                    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(v .as_pointer() ) , )
                })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_58)));
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        w,
        (std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |w| {
            temporary!(__tmp_60: Value<FnPtr<fn(Ptr< std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_59: Value<std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<FnPtr<fn(i32 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = temporary!(
                    __tmp_59,
                    ({
                        temporary!(__tmp_60 = Rc::new(RefCell::new(lambda! ( { let calls : Ptr< i32 > = calls .as_pointer() ;
} , | __return: Ptr< std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , | { calls .with_mut(|__v| { __v. prefix_inc (); }) ;
{ temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7_2(__return.clone(), RvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(9 ))) )) } ;
return ;
;
} ) )));
                        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::and_then_33_class__lambda_at_expected_values_cpp_95_23_ ( LvalueRef::bind(v .as_pointer() ) , __tmp_59.as_pointer() , RvalueRef ::bind ( __tmp_60.as_pointer() ) , )
                    })
                );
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
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::transform_56_class__lambda_at_expected_values_cpp_98_26_ ( RvalueRef::bind(__object) , w.clone() , RvalueRef ::bind ( __tmp_62.as_pointer() ) , )
            })
        }
    );
    {
        {
            {
                let mut __tmp_63 = {
                    ({
                        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(w .as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_63)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(({ (*calls.borrow()) })));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(
        widened,
        (std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |widened| {
            temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<std_expected_int__const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened.clone(), RvalueRef::bind(temporary!(__tmp_64, std_expected_int__const_char_ptr_::constructor_7_1(__tmp_64.as_pointer(), RvalueRef::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(5 ))) )) ) ))
        }
    );
    object!(
        widened2,
        (std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |widened2| {
            temporary!(__tmp_66: Value<std_expected_int__const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened2.clone(), RvalueRef::bind(temporary!(__tmp_66, std_expected_int__const_char_ptr_::constructor_12_2(__tmp_66.as_pointer(), unexpect_38 .with(|rc| *rc.borrow()) , Ptr::<i8 >::from_string_literal(b"e" ) ) ) ))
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
                                ({
                                    temporary!(__tmp_71 = Rc::new(RefCell::new(5_i64)));
                                    operator_eq_106(
                                        LvalueRef::bind(widened.as_pointer()),
                                        LvalueRef::bind(__tmp_71.as_pointer()),
                                    )
                                })
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_70)));
                            libcc2rs::cout()
                        },
                        {
                            ({
                                operator_eq_105(
                                    LvalueRef::bind(widened.as_pointer()),
                                    LvalueRef::bind(widened2.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_69, mut __tmp_72) => {
                            __tmp_69.with_mut(|__v: &mut Stream| __v.put((__tmp_72)));
                            (__tmp_69).clone()
                        }
                    },
                    {
                        ({
                            temporary!(__tmp_74, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__tmp_74.as_pointer(), RvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"e" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))) )) );
                            operator_eq_108(
                                LvalueRef::bind(widened2.as_pointer()),
                                LvalueRef::bind(__tmp_74.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_68, mut __tmp_73) => {
                        __tmp_68.with_mut(|__v: &mut Stream| __v.put((__tmp_73)));
                        (__tmp_68).clone()
                    }
                },
                {
                    (!({
                        temporary!(__tmp_77 = Rc::new(RefCell::new(6_i64)));
                        operator_eq_106(
                            LvalueRef::bind(widened.as_pointer()),
                            LvalueRef::bind(__tmp_77.as_pointer()),
                        )
                    }))
                },
            ) {
                (__tmp_67, mut __tmp_76) => {
                    __tmp_67.with_mut(|__v: &mut Stream| __v.put((__tmp_76)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St19bad_expected_accessI10ParseErrorE"], || {
        {
            temporary!(__tmp_79: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<std_expected_double__ParseError_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_expected_double__ParseError_::value_37(RvalueRef::bind(temporary!(
                    __tmp_78,
                    ({
                        temporary!(
                            __tmp_79 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"w")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        number_113(
                            __tmp_78.as_pointer(),
                            LvalueRef::bind(__tmp_79.as_pointer()),
                        )
                    })
                )))
            })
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
                                        (&(*({
                                            std_bad_expected_access_ParseError_::error_3(
                                                LvalueRef::bind((e).clone()),
                                            )
                                        })
                                        .const_cast()
                                        .upgrade()
                                        .deref())
                                        .what),
                                    ))
                                });
                            };
                            {
                                let __bytes =
                                    (Ptr::<i8>::from_string_literal(b"|")).to_c_u8_bytes();
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                libcc2rs::cout()
                            }
                        },
                        {
                            ({
                                std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                    field_ptr!(e, __base),
                                ))
                            })
                        },
                    ) {
                        (__tmp_80, mut __tmp_81) => {
                            let __bytes = (__tmp_81).to_c_u8_bytes();
                            __tmp_80.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        }
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
            ({
                std_expected_void__int_::value_26(RvalueRef::bind(temporary!(
                    __tmp_82,
                    std_expected_void__int_::constructor_10_1(
                        __tmp_82.as_pointer(),
                        unexpect_38.with(|rc| *rc.borrow()),
                        RvalueRef::bind(temporary!(__tmp_83 = Rc::new(RefCell::new(3))))
                    )
                )))
            })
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
                            ({
                                std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                    (e).clone(),
                                ))
                            })
                        };
                        let __bytes = (__tmp_84).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
        (std_expected_std_vector_int__std_allocator_int____int_),
        |list| {
            temporary!(__tmp_86: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_85: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_std_vector_int__std_allocator_int____int_::constructor_11_1(
                list.clone(),
                Tag::new(),
                ParameterObject::bind(temporary!(
                    __tmp_85 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_86 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))
                        )
                        .decay()),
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
                            ( ( (( * ( { std_expected_std_vector_int__std_allocator_int____int_ :: operator_arrow_27 ( LvalueRef::bind(list .as_pointer() ) , ) } ) .upgrade().deref() ) ).size() ) as u64 )
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_88)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        libcc2rs::cout()
                    }
                },
                {
                    (((*temporary!(__tmp_90, ( { temporary!(__tmp_91, CxxVector::construct((__tmp_91.as_pointer()), ()) ); std_expected_std_vector_int__std_allocator_int____int_::value_or_42_class_std_vector_int_ ( LvalueRef::bind(list .as_pointer() ) , __tmp_90.as_pointer() , RvalueRef ::bind ( __tmp_91.as_pointer() ) , ) } ) ) .upgrade().deref()) ).back() .read())
                },
            ) {
                (__tmp_87, mut __tmp_89) => {
                    __tmp_87.with_mut(|__v: &mut Stream| __v.put((__tmp_89)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        }
    };
    object!(flag, (std_expected_bool__int_), |flag| {
        temporary!(__tmp_92: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_bool__int_::constructor_7_1(
            flag.clone(),
            RvalueRef::bind(temporary!(__tmp_92 = Rc::new(RefCell::new(false)))),
        )
    });
    {
        match (
            {
                let mut __tmp_94 = {
                    ({ std_expected_bool__int_::has_value(LvalueRef::bind(flag.as_pointer())) })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_94)));
                libcc2rs::cout()
            },
            {
                (({
                    std_expected_bool__int_::operator_deref_29(LvalueRef::bind(flag.as_pointer()))
                })
                .as_pointer()
                .read())
            },
        ) {
            (__tmp_93, mut __tmp_95) => {
                __tmp_93.with_mut(|__v: &mut Stream| __v.put((__tmp_95)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    0
}
pub fn throwing___throw_invalid_argument_116(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_117(mut what: Ptr<i8>) {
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
pub fn stod_114(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod(((begin).clone()), (after.as_pointer()));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        ({ throwing___throw_invalid_argument_116(Ptr::<i8>::from_string_literal(b"stod")) });
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        ({ throwing___throw_out_of_range_117(Ptr::<i8>::from_string_literal(b"stod")) });
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_bool__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_bool__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_bool__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_bool__int_::move_assign is never defined")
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
impl CopyAssignable for std_expected_double__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_double__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__int_::move_assign is never defined")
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
impl CopyAssignable for std_expected_int__const_char_ptr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_int__const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_int__const_char_ptr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_int__const_char_ptr_::move_assign is never defined")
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
impl CopyAssignable for std_expected_void__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_void__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_void__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_void__int_::move_assign is never defined")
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
    let _ = copies__6.with(|_| ());
    let _ = moves__9.with(|_| ());
    let _ = copy_assigns__12.with(|_| ());
    let _ = move_assigns__17.with(|_| ());
    let _ = copies__24.with(|_| ());
    let _ = moves__27.with(|_| ());
    let _ = copy_assigns__30.with(|_| ());
    let _ = move_assigns__35.with(|_| ());
    let _ = copies__39.with(|_| ());
    let _ = moves__40.with(|_| ());
    let _ = copy_assigns__41.with(|_| ());
    let _ = move_assigns__42.with(|_| ());
    let _ = copies__43.with(|_| ());
    let _ = moves__45.with(|_| ());
    let _ = copy_assigns__47.with(|_| ());
    let _ = move_assigns__50.with(|_| ());
    let _ = copies__52.with(|_| ());
    let _ = moves__54.with(|_| ());
    let _ = copy_assigns__56.with(|_| ());
    let _ = move_assigns__59.with(|_| ());
    let _ = copy_assigns__61.with(|_| ());
    let _ = move_assigns__62.with(|_| ());
    let _ = copies__63.with(|_| ());
    let _ = moves__64.with(|_| ());
    let _ = copy_assigns__65.with(|_| ());
    let _ = move_assigns__66.with(|_| ());
    let _ = copies__67.with(|_| ());
    let _ = moves__69.with(|_| ());
    let _ = copy_assigns__71.with(|_| ());
    let _ = move_assigns__74.with(|_| ());
    let _ = copies__76.with(|_| ());
    let _ = moves__78.with(|_| ());
    let _ = copy_assigns__80.with(|_| ());
    let _ = move_assigns__83.with(|_| ());
    let _ = copy_assigns__85.with(|_| ());
    let _ = move_assigns__86.with(|_| ());
    let _ = copies__87.with(|_| ());
    let _ = moves__89.with(|_| ());
    let _ = copy_assigns__91.with(|_| ());
    let _ = move_assigns__94.with(|_| ());
    let _ = copies__96.with(|_| ());
    let _ = moves__98.with(|_| ());
    let _ = copy_assigns__100.with(|_| ());
    let _ = move_assigns__103.with(|_| ());
    let _ = unexpect_38.with(|_| ());
}
