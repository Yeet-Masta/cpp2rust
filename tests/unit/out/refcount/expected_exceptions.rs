extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(
    __return: Ptr<Obj_1__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), RvalueRef::bind((args).clone()))
        });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(
    __return: Ptr<Obj_2__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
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
pub fn __invoke_2(
    __return: Ptr<Obj_1__false_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>)>>,
    args: RvalueRef<Obj_1__false_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), RvalueRef::bind((args).clone()))
        });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(
    __return: Ptr<Obj_2__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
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
    __return: Ptr<Obj_1__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), RvalueRef::bind((args).clone()))
        });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(
    __return: Ptr<Obj_2__false_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>)>>,
    args: LvalueRef<Obj_2__false_>,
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
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_10_1(this: Ptr<Self>, _a0: Tag<()>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            Obj_1__true_::constructor_1(__p.clone(), (args.read()));
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_10_2(this: Ptr<Self>, _a0: Tag<()>, args: LvalueRef<Obj_1__true_>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            Obj_1__true_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            Obj_2__true_::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_12_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_14_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            ({
                __invoke_0(
                    __p.clone(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            });
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_15_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            ({
                __invoke_1(
                    __p.clone(),
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((error).clone()),
                )
            });
            __p
        });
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
pub struct std_expected_Obj_1__true___Obj_2__true__ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Obj_1__true_>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Obj_2__true_>,
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) {
        let other = other.const_cast();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            let __rhs = {
                let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                Obj_1__true_::constructor_2(
                    __p.clone(),
                    LvalueRef::bind(other.with(|__s| __s.value_.clone())),
                );
                __p
            };
            field!(this, value_).write(__rhs);
        } else {
            let __rhs = {
                let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                Obj_2__true_::constructor_2(
                    __p.clone(),
                    LvalueRef::bind(other.with(|__s| __s.error_.clone())),
                );
                __p
            };
            field!(this, error_).write(__rhs);
        }
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_expected_Obj_1__true___Obj_2__true__>) {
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
                std_expected_Obj_1__true___Obj_2__true__::swap(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            });
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(other.with(|__s| __s.error_.clone())))
            );
            {
                let __p = other.with(|__s| __s.error_.clone());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            field!(other, error_).write(Ptr::<Obj_2__true_>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                    Obj_1__true_::constructor_3(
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
                    let __rhs = {
                        let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                        Obj_2__true_::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(error.as_pointer()),
                        );
                        __p
                    };
                    field!(other, error_).write(__rhs);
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
            field!(this, value_).write(Ptr::<Obj_1__true_>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind(error.as_pointer()));
                __p
            };
            field!(this, error_).write(__rhs);
        }
    }
    pub fn operator_arrow_26(this: LvalueRef<Const<Self>>) -> Ptr<Obj_1__true_> {
        let this = this.const_cast();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
    pub fn transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_Obj_1__true___Obj_2__true__::constructor_10_2(
                __return.clone(),
                Tag::new(),
                LvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_15_6(
            __return.clone(),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    pub fn transform_56_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_Obj_1__true___Obj_2__true__::constructor_14_5(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_4(
            __return.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    fn assign_value_63_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = value);
            return;
        }
        ({
            cpp2rust_reinit_expected_21(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_value_63_struct_Obj_1__true_(this: LvalueRef<Self>, value: RvalueRef<Obj_1__true_>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = RvalueRef(value));
            return;
        }
        ({
            cpp2rust_reinit_expected_22(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                RvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_error_64_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.error_.clone()) = error);
            return;
        }
        ({
            cpp2rust_reinit_expected_23(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind((error).clone()),
            )
        });
    }
    fn assign_error_64_struct_Obj_2__true_(this: LvalueRef<Self>, error: RvalueRef<Obj_2__true_>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.error_.clone()) = RvalueRef(error));
            return;
        }
        ({
            cpp2rust_reinit_expected_24(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                RvalueRef::bind((error).clone()),
            )
        });
    }
}
impl Destructible for std_expected_Obj_1__true___Obj_2__true__ {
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
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__true__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__true__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this == (other)) {
            return LvalueRef::bind((this).clone());
        }
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            ({
                std_expected_Obj_1__true___Obj_2__true__::assign_value_63_struct_Obj_1__true__ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(other.with(|__s| __s.value_.clone())),
                )
            });
        } else {
            ({
                std_expected_Obj_1__true___Obj_2__true__::assign_error_64_struct_Obj_2__true__ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(other.with(|__s| __s.error_.clone())),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_expected_Obj_1__true___Obj_2__true__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__true___Obj_2__true__>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__true__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this == (other)) {
            return LvalueRef::bind((this).clone());
        }
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            ({
                std_expected_Obj_1__true___Obj_2__true__::assign_value_63_struct_Obj_1__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(other.with(|__s| __s.value_.clone())),
                )
            });
        } else {
            ({
                std_expected_Obj_1__true___Obj_2__true__::assign_error_64_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(other.with(|__s| __s.error_.clone())),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_10_1(this: Ptr<Self>, _a0: Tag<()>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__false_ as ZeroInitialization>::zero_init());
            Obj_1__false_::constructor_1(__p.clone(), (args.read()));
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_10_2(this: Ptr<Self>, _a0: Tag<()>, args: LvalueRef<Obj_1__false_>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__false_ as ZeroInitialization>::zero_init());
            Obj_1__false_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__false_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            Obj_2__true_::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_12_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__false_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_14_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>)>>,
        args: RvalueRef<Obj_1__false_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__false_ as ZeroInitialization>::zero_init());
            ({
                __invoke_2(
                    __p.clone(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            });
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_15_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__false_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            ({
                __invoke_3(
                    __p.clone(),
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((error).clone()),
                )
            });
            __p
        });
    }
}
libcc2rs::shared_static!(
    static copies__25: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__27: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__29: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((false) || (true)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__32: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((false) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_Obj_1__false___Obj_2__true__ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Obj_1__false_>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Obj_2__true_>,
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) {
        let other = other.const_cast();
        field!(this, value_).write(Ptr::<Obj_1__false_>::null());
        field!(this, error_).write(Ptr::<Obj_2__true_>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            let __rhs = {
                let __p = Ptr::alloc(<Obj_1__false_ as ZeroInitialization>::zero_init());
                Obj_1__false_::constructor_2(
                    __p.clone(),
                    LvalueRef::bind(other.with(|__s| __s.value_.clone())),
                );
                __p
            };
            field!(this, value_).write(__rhs);
        } else {
            let __rhs = {
                let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                Obj_2__true_::constructor_2(
                    __p.clone(),
                    LvalueRef::bind(other.with(|__s| __s.error_.clone())),
                );
                __p
            };
            field!(this, error_).write(__rhs);
        }
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__false___Obj_2__true__>,
    ) {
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
                std_expected_Obj_1__false___Obj_2__true__::swap(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            });
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(other.with(|__s| __s.error_.clone())))
            );
            {
                let __p = other.with(|__s| __s.error_.clone());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            field!(other, error_).write(Ptr::<Obj_2__true_>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Obj_1__false_ as ZeroInitialization>::zero_init());
                    Obj_1__false_::constructor_3(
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
                    let __rhs = {
                        let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                        Obj_2__true_::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(error.as_pointer()),
                        );
                        __p
                    };
                    field!(other, error_).write(__rhs);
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
            field!(this, value_).write(Ptr::<Obj_1__false_>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind(error.as_pointer()));
                __p
            };
            field!(this, error_).write(__rhs);
        }
    }
    pub fn operator_arrow_26(this: LvalueRef<Const<Self>>) -> Ptr<Obj_1__false_> {
        let this = this.const_cast();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
    pub fn transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__false___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_Obj_1__false___Obj_2__true__::constructor_10_2(
                __return.clone(),
                Tag::new(),
                LvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_15_6(
            __return.clone(),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    pub fn transform_56_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__false___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_Obj_1__false___Obj_2__true__::constructor_14_5(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_4(
            __return.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    fn assign_value_63_struct_Obj_1__false__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Obj_1__false_>,
    ) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = value);
            return;
        }
        ({
            cpp2rust_reinit_expected_34(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_value_63_struct_Obj_1__false_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__false_>,
    ) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = RvalueRef(value));
            return;
        }
        ({
            cpp2rust_reinit_expected_35(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                RvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_error_64_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.error_.clone()) = error);
            return;
        }
        ({
            cpp2rust_reinit_expected_36(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind((error).clone()),
            )
        });
    }
    fn assign_error_64_struct_Obj_2__true_(this: LvalueRef<Self>, error: RvalueRef<Obj_2__true_>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.error_.clone()) = RvalueRef(error));
            return;
        }
        ({
            cpp2rust_reinit_expected_37(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                RvalueRef::bind((error).clone()),
            )
        });
    }
}
impl Destructible for std_expected_Obj_1__false___Obj_2__true__ {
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
impl CopyAssignable for std_expected_Obj_1__false___Obj_2__true__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__false___Obj_2__true__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this == (other)) {
            return LvalueRef::bind((this).clone());
        }
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            ({
                std_expected_Obj_1__false___Obj_2__true__::assign_value_63_struct_Obj_1__false__ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(other.with(|__s| __s.value_.clone())),
                )
            });
        } else {
            ({
                std_expected_Obj_1__false___Obj_2__true__::assign_error_64_struct_Obj_2__true__ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(other.with(|__s| __s.error_.clone())),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_expected_Obj_1__false___Obj_2__true__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__false___Obj_2__true__>,
    ) -> LvalueRef<std_expected_Obj_1__false___Obj_2__true__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this == (other)) {
            return LvalueRef::bind((this).clone());
        }
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            ({
                std_expected_Obj_1__false___Obj_2__true__::assign_value_63_struct_Obj_1__false_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(other.with(|__s| __s.value_.clone())),
                )
            });
        } else {
            ({
                std_expected_Obj_1__false___Obj_2__true__::assign_error_64_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(other.with(|__s| __s.error_.clone())),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_10_1(this: Ptr<Self>, _a0: Tag<()>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            Obj_1__true_::constructor_1(__p.clone(), (args.read()));
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__false_>::null());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_10_2(this: Ptr<Self>, _a0: Tag<()>, args: LvalueRef<Obj_1__true_>) {
        let args = args.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            Obj_1__true_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__false_>::null());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__false_ as ZeroInitialization>::zero_init());
            Obj_2__false_::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_12_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let args = args.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__false_ as ZeroInitialization>::zero_init());
            Obj_2__false_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_14_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, value_).write({
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            ({
                __invoke_4(
                    __p.clone(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            });
            __p
        });
        field!(this, error_).write(Ptr::<Obj_2__false_>::null());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_15_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>)>>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write({
            let __p = Ptr::alloc(<Obj_2__false_ as ZeroInitialization>::zero_init());
            ({
                __invoke_5(
                    __p.clone(),
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((error).clone()),
                )
            });
            __p
        });
    }
}
libcc2rs::shared_static!(
    static copies__38: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static moves__40: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static copy_assigns__42: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (false)),
    ));
);
libcc2rs::shared_static!(
    static move_assigns__45: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (false)),
    ));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_expected_Obj_1__true___Obj_2__false__ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Obj_1__true_>,
    #[offset(8)]
    #[byte_size(8)]
    error_: Ptr<Obj_2__false_>,
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) {
        let other = other.const_cast();
        field!(this, value_).write(Ptr::<Obj_1__true_>::null());
        field!(this, error_).write(Ptr::<Obj_2__false_>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            let __rhs = {
                let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                Obj_1__true_::constructor_2(
                    __p.clone(),
                    LvalueRef::bind(other.with(|__s| __s.value_.clone())),
                );
                __p
            };
            field!(this, value_).write(__rhs);
        } else {
            let __rhs = {
                let __p = Ptr::alloc(<Obj_2__false_ as ZeroInitialization>::zero_init());
                Obj_2__false_::constructor_2(
                    __p.clone(),
                    LvalueRef::bind(other.with(|__s| __s.error_.clone())),
                );
                __p
            };
            field!(this, error_).write(__rhs);
        }
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__true___Obj_2__false__>,
    ) {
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
                std_expected_Obj_1__true___Obj_2__false__::swap(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            });
        } else {
            object!(
                value,
                Obj_1__true_::constructor_3(RvalueRef::bind(this.with(|__s| __s.value_.clone())))
            );
            {
                let __p = this.with(|__s| __s.value_.clone());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            field!(this, value_).write(Ptr::<Obj_1__true_>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Obj_2__false_ as ZeroInitialization>::zero_init());
                    Obj_2__false_::constructor_3(
                        __p.clone(),
                        RvalueRef::bind(other.with(|__s| __s.error_.clone())),
                    );
                    __p
                };
                field!(this, error_).write(__rhs);
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    let __rhs = {
                        let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                        Obj_1__true_::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(value.as_pointer()),
                        );
                        __p
                    };
                    field!(this, value_).write(__rhs);
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                let __p = other.with(|__s| __s.error_.clone());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            field!(other, error_).write(Ptr::<Obj_2__false_>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                Obj_1__true_::constructor_3(__p.clone(), RvalueRef::bind(value.as_pointer()));
                __p
            };
            field!(other, value_).write(__rhs);
        }
    }
    pub fn operator_arrow_26(this: LvalueRef<Const<Self>>) -> Ptr<Obj_1__true_> {
        let this = this.const_cast();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__false_>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.error_.clone()));
    }
    pub fn transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__false__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_Obj_1__true___Obj_2__false__::constructor_10_2(
                __return.clone(),
                Tag::new(),
                LvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_15_6(
            __return.clone(),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    pub fn transform_56_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__false__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            std_expected_Obj_1__true___Obj_2__false__::constructor_14_5(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(this.with(|__s| __s.value_.clone())),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_4(
            __return.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(this.with(|__s| __s.error_.clone())),
        );
        return;
    }
    fn assign_value_63_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = value);
            return;
        }
        ({
            cpp2rust_reinit_expected_47(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_value_63_struct_Obj_1__true_(this: LvalueRef<Self>, value: RvalueRef<Obj_1__true_>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = RvalueRef(value));
            return;
        }
        ({
            cpp2rust_reinit_expected_48(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind(field_ptr!(this, error_)),
                RvalueRef::bind((value).clone()),
            )
        });
    }
    fn assign_error_64_struct_Obj_2__false__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.error_.clone()) = error);
            return;
        }
        ({
            cpp2rust_reinit_expected_49(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind((error).clone()),
            )
        });
    }
    fn assign_error_64_struct_Obj_2__false_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__false_>,
    ) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !((this.with(|__s| __s.error_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.error_.clone()) = RvalueRef(error));
            return;
        }
        ({
            cpp2rust_reinit_expected_50(
                LvalueRef::bind(field_ptr!(this, error_)),
                LvalueRef::bind(field_ptr!(this, value_)),
                RvalueRef::bind((error).clone()),
            )
        });
    }
}
impl Destructible for std_expected_Obj_1__true___Obj_2__false__ {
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
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__false__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__false__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this == (other)) {
            return LvalueRef::bind((this).clone());
        }
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            ({
                std_expected_Obj_1__true___Obj_2__false__::assign_value_63_struct_Obj_1__true__ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(other.with(|__s| __s.value_.clone())),
                )
            });
        } else {
            ({
                std_expected_Obj_1__true___Obj_2__false__::assign_error_64_struct_Obj_2__false__ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(other.with(|__s| __s.error_.clone())),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_expected_Obj_1__true___Obj_2__false__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__true___Obj_2__false__>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__false__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this == (other)) {
            return LvalueRef::bind((this).clone());
        }
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            ({
                std_expected_Obj_1__true___Obj_2__false__::assign_value_63_struct_Obj_1__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(other.with(|__s| __s.value_.clone())),
                )
            });
        } else {
            ({
                std_expected_Obj_1__true___Obj_2__false__::assign_error_64_struct_Obj_2__false_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(other.with(|__s| __s.error_.clone())),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unexpect_t {}
libcc2rs::shared_static!(
    pub static unexpect_20: Value<std_unexpect_t> =
        Rc::new(RefCell::new(<std_unexpect_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_expected_unusable {}
impl std_cpp2rust_expected_unusable {}
pub fn cpp2rust_reinit_expected_21(
    to: LvalueRef<Ptr<Obj_1__true_>>,
    from: LvalueRef<Ptr<Obj_2__true_>>,
    arg: LvalueRef<Obj_1__true_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                object,
                Obj_1__true_::constructor_2(LvalueRef::bind((arg).clone()))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_2__true_>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                Obj_1__true_::constructor_3(__p.clone(), RvalueRef::bind(object.as_pointer()));
                __p
            };
            to.write(__rhs);
        }
    }
}
pub fn cpp2rust_reinit_expected_23(
    to: LvalueRef<Ptr<Obj_2__true_>>,
    from: LvalueRef<Ptr<Obj_1__true_>>,
    arg: LvalueRef<Obj_2__true_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                object,
                Obj_2__true_::constructor_2(LvalueRef::bind((arg).clone()))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_1__true_>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind(object.as_pointer()));
                __p
            };
            to.write(__rhs);
        }
    }
}
pub fn cpp2rust_reinit_expected_22(
    to: LvalueRef<Ptr<Obj_1__true_>>,
    from: LvalueRef<Ptr<Obj_2__true_>>,
    arg: RvalueRef<Obj_1__true_>,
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
        from.write(Ptr::<Obj_2__true_>::null());
        let __rhs = {
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            Obj_1__true_::constructor_3(__p.clone(), RvalueRef::bind((arg).clone()));
            __p
        };
        to.write(__rhs);
    }
}
pub fn cpp2rust_reinit_expected_24(
    to: LvalueRef<Ptr<Obj_2__true_>>,
    from: LvalueRef<Ptr<Obj_1__true_>>,
    arg: RvalueRef<Obj_2__true_>,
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
        from.write(Ptr::<Obj_1__true_>::null());
        let __rhs = {
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind((arg).clone()));
            __p
        };
        to.write(__rhs);
    }
}
pub fn cpp2rust_reinit_expected_34(
    to: LvalueRef<Ptr<Obj_1__false_>>,
    from: LvalueRef<Ptr<Obj_2__true_>>,
    arg: LvalueRef<Obj_1__false_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                saved,
                Obj_2__true_::constructor_3(RvalueRef::bind((from.read())))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_2__true_>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Obj_1__false_ as ZeroInitialization>::zero_init());
                    Obj_1__false_::constructor_2(__p.clone(), LvalueRef::bind((arg).clone()));
                    __p
                };
                to.write(__rhs);
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    let __rhs = {
                        let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                        Obj_2__true_::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(saved.as_pointer()),
                        );
                        __p
                    };
                    from.write(__rhs);
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
    }
}
pub fn cpp2rust_reinit_expected_36(
    to: LvalueRef<Ptr<Obj_2__true_>>,
    from: LvalueRef<Ptr<Obj_1__false_>>,
    arg: LvalueRef<Obj_2__true_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                object,
                Obj_2__true_::constructor_2(LvalueRef::bind((arg).clone()))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_1__false_>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind(object.as_pointer()));
                __p
            };
            to.write(__rhs);
        }
    }
}
pub fn cpp2rust_reinit_expected_35(
    to: LvalueRef<Ptr<Obj_1__false_>>,
    from: LvalueRef<Ptr<Obj_2__true_>>,
    arg: RvalueRef<Obj_1__false_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                saved,
                Obj_2__true_::constructor_3(RvalueRef::bind((from.read())))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_2__true_>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Obj_1__false_ as ZeroInitialization>::zero_init());
                    Obj_1__false_::constructor_3(__p.clone(), RvalueRef::bind((arg).clone()));
                    __p
                };
                to.write(__rhs);
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    let __rhs = {
                        let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
                        Obj_2__true_::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(saved.as_pointer()),
                        );
                        __p
                    };
                    from.write(__rhs);
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
    }
}
pub fn cpp2rust_reinit_expected_37(
    to: LvalueRef<Ptr<Obj_2__true_>>,
    from: LvalueRef<Ptr<Obj_1__false_>>,
    arg: RvalueRef<Obj_2__true_>,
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
        from.write(Ptr::<Obj_1__false_>::null());
        let __rhs = {
            let __p = Ptr::alloc(<Obj_2__true_ as ZeroInitialization>::zero_init());
            Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind((arg).clone()));
            __p
        };
        to.write(__rhs);
    }
}
pub fn cpp2rust_reinit_expected_47(
    to: LvalueRef<Ptr<Obj_1__true_>>,
    from: LvalueRef<Ptr<Obj_2__false_>>,
    arg: LvalueRef<Obj_1__true_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                object,
                Obj_1__true_::constructor_2(LvalueRef::bind((arg).clone()))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_2__false_>::null());
            let __rhs = {
                let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                Obj_1__true_::constructor_3(__p.clone(), RvalueRef::bind(object.as_pointer()));
                __p
            };
            to.write(__rhs);
        }
    }
}
pub fn cpp2rust_reinit_expected_49(
    to: LvalueRef<Ptr<Obj_2__false_>>,
    from: LvalueRef<Ptr<Obj_1__true_>>,
    arg: LvalueRef<Obj_2__false_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                saved,
                Obj_1__true_::constructor_3(RvalueRef::bind((from.read())))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_1__true_>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Obj_2__false_ as ZeroInitialization>::zero_init());
                    Obj_2__false_::constructor_2(__p.clone(), LvalueRef::bind((arg).clone()));
                    __p
                };
                to.write(__rhs);
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    let __rhs = {
                        let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                        Obj_1__true_::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(saved.as_pointer()),
                        );
                        __p
                    };
                    from.write(__rhs);
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
    }
}
pub fn cpp2rust_reinit_expected_48(
    to: LvalueRef<Ptr<Obj_1__true_>>,
    from: LvalueRef<Ptr<Obj_2__false_>>,
    arg: RvalueRef<Obj_1__true_>,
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
        from.write(Ptr::<Obj_2__false_>::null());
        let __rhs = {
            let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
            Obj_1__true_::constructor_3(__p.clone(), RvalueRef::bind((arg).clone()));
            __p
        };
        to.write(__rhs);
    }
}
pub fn cpp2rust_reinit_expected_50(
    to: LvalueRef<Ptr<Obj_2__false_>>,
    from: LvalueRef<Ptr<Obj_1__true_>>,
    arg: RvalueRef<Obj_2__false_>,
) {
    let to = to.as_pointer();
    let from = from.as_pointer();
    let arg = arg.as_pointer();
    {
        {
            object!(
                saved,
                Obj_1__true_::constructor_3(RvalueRef::bind((from.read())))
            );
            {
                let __p = (from.read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
            from.write(Ptr::<Obj_1__true_>::null());
            match ::libcc2rs::catch::<()>(&["..."], || {
                let __rhs = {
                    let __p = Ptr::alloc(<Obj_2__false_ as ZeroInitialization>::zero_init());
                    Obj_2__false_::constructor_3(__p.clone(), RvalueRef::bind((arg).clone()));
                    __p
                };
                to.write(__rhs);
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    let __rhs = {
                        let __p = Ptr::alloc(<Obj_1__true_ as ZeroInitialization>::zero_init());
                        Obj_1__true_::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(saved.as_pointer()),
                        );
                        __p
                    };
                    from.write(__rhs);
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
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
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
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
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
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
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
libcc2rs::shared_static!(
    pub static budget_51: Value<i32> = Rc::new(RefCell::new(100));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Obj_1__true_ {
    #[offset(0)]
    pub v: i32,
}
impl Obj_1__true_ {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_0 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Obj_1__true_>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        if ((*(*budget_51.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"copy"),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_1 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Obj_1__true_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        {}
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_2 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
impl CopyAssignable for Obj_1__true_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_1__true_>>,
    ) -> LvalueRef<Obj_1__true_> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_3 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Obj_1__true_ {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Obj_1__true_>) -> LvalueRef<Obj_1__true_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_4 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_4)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Obj_1__true_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_5 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Obj_2__true_ {
    #[offset(0)]
    pub v: i32,
}
impl Obj_2__true_ {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_6 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Obj_2__true_>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        if ((*(*budget_51.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"copy"),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_7 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Obj_2__true_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        {}
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_8 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
impl CopyAssignable for Obj_2__true_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_2__true_>>,
    ) -> LvalueRef<Obj_2__true_> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_9 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Obj_2__true_ {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Obj_2__true_>) -> LvalueRef<Obj_2__true_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_10 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Obj_2__true_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_11 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_11)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Obj_1__false_ {
    #[offset(0)]
    pub v: i32,
}
impl Obj_1__false_ {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_12 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_12)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Obj_1__false_>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        if ((*(*budget_51.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"copy"),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_13 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Obj_1__false_>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        if (!(false)) && ((*(*budget_51.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"move"),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_14 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
impl CopyAssignable for Obj_1__false_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_1__false_>>,
    ) -> LvalueRef<Obj_1__false_> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_15 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Obj_1__false_ {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Obj_1__false_>) -> LvalueRef<Obj_1__false_> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_16 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Obj_1__false_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_17 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Obj_2__false_ {
    #[offset(0)]
    pub v: i32,
}
impl Obj_2__false_ {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_18 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Obj_2__false_>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        if ((*(*budget_51.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"copy"),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_19 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Obj_2__false_>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        if (!(false)) && ((*(*budget_51.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"move"),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_20 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_20)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
impl CopyAssignable for Obj_2__false_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_2__false_>>,
    ) -> LvalueRef<Obj_2__false_> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_21 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_21)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Obj_2__false_ {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Obj_2__false_>) -> LvalueRef<Obj_2__false_> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_22 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_22)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Obj_2__false_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_23 = { this.with(|__s| __s.v) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_23)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn show_52(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>) {
    let x = x.const_cast();
    if ({ std_expected_Obj_1__true___Obj_2__true__::to_bool(LvalueRef::bind((x).clone())) }) {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[v")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_expected_Obj_1__true___Obj_2__true__::operator_arrow_26(
                            LvalueRef::bind((x).clone()),
                        )
                    })
                    .with(|__s| __s.v)
                },
            ) {
                (__tmp_24, mut __tmp_25) => {
                    __tmp_24.with_mut(|__v: &mut Stream| __v.put((__tmp_25)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    } else {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[e")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_expected_Obj_1__true___Obj_2__true__::error_38(LvalueRef::bind(
                            (x).clone(),
                        ))
                    })
                    .const_cast()
                    .with(|__s| __s.v)
                },
            ) {
                (__tmp_26, mut __tmp_27) => {
                    __tmp_26.with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn show_53(x: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>) {
    let x = x.const_cast();
    if ({ std_expected_Obj_1__false___Obj_2__true__::to_bool(LvalueRef::bind((x).clone())) }) {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[v")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_expected_Obj_1__false___Obj_2__true__::operator_arrow_26(
                            LvalueRef::bind((x).clone()),
                        )
                    })
                    .with(|__s| __s.v)
                },
            ) {
                (__tmp_28, mut __tmp_29) => {
                    __tmp_28.with_mut(|__v: &mut Stream| __v.put((__tmp_29)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    } else {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[e")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_expected_Obj_1__false___Obj_2__true__::error_38(LvalueRef::bind(
                            (x).clone(),
                        ))
                    })
                    .const_cast()
                    .with(|__s| __s.v)
                },
            ) {
                (__tmp_30, mut __tmp_31) => {
                    __tmp_30.with_mut(|__v: &mut Stream| __v.put((__tmp_31)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn show_54(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>) {
    let x = x.const_cast();
    if ({ std_expected_Obj_1__true___Obj_2__false__::to_bool(LvalueRef::bind((x).clone())) }) {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[v")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_expected_Obj_1__true___Obj_2__false__::operator_arrow_26(
                            LvalueRef::bind((x).clone()),
                        )
                    })
                    .with(|__s| __s.v)
                },
            ) {
                (__tmp_32, mut __tmp_33) => {
                    __tmp_32.with_mut(|__v: &mut Stream| __v.put((__tmp_33)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    } else {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[e")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_expected_Obj_1__true___Obj_2__false__::error_38(LvalueRef::bind(
                            (x).clone(),
                        ))
                    })
                    .const_cast()
                    .with(|__s| __s.v)
                },
            ) {
                (__tmp_34, mut __tmp_35) => {
                    __tmp_34.with_mut(|__v: &mut Stream| __v.put((__tmp_35)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn run_55() {
    {
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"== ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((true)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((true)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(a, (std_expected_Obj_1__true___Obj_2__true__), |a| {
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
            a.clone(),
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(b, (std_expected_Obj_1__true___Obj_2__true__), |b| {
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_3(
            b.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(6)))),
        )
    });
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\ncopy ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
        ({ show_52(LvalueRef::bind(d.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nassign ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        assign!(c = b);
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
        assign!(c = a);
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
        assign!(c = a);
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nmove ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        assign!(c = RvalueRef(d));
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
        ({ show_52(LvalueRef::bind(d.as_pointer())) });
        {
            temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<std_expected_Obj_1__true___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_38,
                    std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
                        __tmp_38.as_pointer(),
                        Tag::new(),
                        RvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(8))))
                    )
                );
                assign!(c = RvalueRef(__tmp_38))
            })
        };
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nswap ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        ({
            std_expected_Obj_1__true___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        });
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
        ({ show_52(LvalueRef::bind(d.as_pointer())) });
        ({
            std_expected_Obj_1__true___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        });
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
        ({ show_52(LvalueRef::bind(d.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nthrow ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        budget_51.with(|rc| *rc.borrow_mut() = 0);
        match ::libcc2rs::catch::<()>(&["St9exception"], || {
            assign!(c = b);
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"ok ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                    let e: Ptr<std_exception> = (__thrown).clone();
                    {
                        {
                            let mut __tmp_40 =
                                { ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) }) };
                            let __bytes = (__tmp_40).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                        {
                            let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        budget_51.with(|rc| *rc.borrow_mut() = 100);
        ({ show_52(LvalueRef::bind(c.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nfunc ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(r, (std_expected_Obj_1__true___Obj_2__true__), |r| {
            temporary!(__tmp_41: Value<std_expected_Obj_1__true___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<FnPtr<fn(Ptr< Obj_1__true_ > ,RvalueRef<Obj_1__true_ >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = temporary!(
                    __tmp_41,
                    std_expected_Obj_1__true___Obj_2__true__::constructor_3(
                        __tmp_41.as_pointer(),
                        LvalueRef::bind(a.as_pointer())
                    )
                );
                temporary!(
                    __tmp_42 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>),
                    >::new(
                        |__return: Ptr<Obj_1__true_>, t: RvalueRef<Obj_1__true_>| {
                            {
                                let t = t.as_pointer();
                                Obj_1__true_::constructor_1(
                                    __return.clone(),
                                    (t.with(|__s| __s.v) + 1),
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_56_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_42.as_pointer() ) , )
            })
        });
        ({ show_52(LvalueRef::bind(r.as_pointer())) });
        object!(s, (std_expected_Obj_1__true___Obj_2__true__), |s| {
            temporary!(__tmp_43: Value<FnPtr<fn(Ptr< Obj_2__true_ > ,LvalueRef<Const<Obj_2__true_ >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_43 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>),
                    >::new(
                        |__return: Ptr<Obj_2__true_>, e: LvalueRef<Const<Obj_2__true_>>| {
                            {
                                let e = e.const_cast();
                                Obj_2__true_::constructor_1(
                                    __return.clone(),
                                    (e.with(|__s| __s.v) * 2),
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(b .as_pointer() ) , s.clone() , RvalueRef ::bind ( __tmp_43.as_pointer() ) , )
            })
        });
        ({ show_52(LvalueRef::bind(s.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nend ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn run_56() {
    {
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"== ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((false)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((true)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(a, (std_expected_Obj_1__false___Obj_2__true__), |a| {
        temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
            a.clone(),
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(b, (std_expected_Obj_1__false___Obj_2__true__), |b| {
        temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_3(
            b.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(6)))),
        )
    });
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\ncopy ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
        ({ show_53(LvalueRef::bind(d.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nassign ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        assign!(c = b);
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
        assign!(c = a);
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
        assign!(c = a);
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nmove ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        assign!(c = RvalueRef(d));
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
        ({ show_53(LvalueRef::bind(d.as_pointer())) });
        {
            temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<std_expected_Obj_1__false___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_46,
                    std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
                        __tmp_46.as_pointer(),
                        Tag::new(),
                        RvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(8))))
                    )
                );
                assign!(c = RvalueRef(__tmp_46))
            })
        };
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nswap ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        ({
            std_expected_Obj_1__false___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        });
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
        ({ show_53(LvalueRef::bind(d.as_pointer())) });
        ({
            std_expected_Obj_1__false___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        });
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
        ({ show_53(LvalueRef::bind(d.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nthrow ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        budget_51.with(|rc| *rc.borrow_mut() = 0);
        match ::libcc2rs::catch::<()>(&["St9exception"], || {
            assign!(c = b);
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"ok ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                    let e: Ptr<std_exception> = (__thrown).clone();
                    {
                        {
                            let mut __tmp_48 =
                                { ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) }) };
                            let __bytes = (__tmp_48).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                        {
                            let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        budget_51.with(|rc| *rc.borrow_mut() = 100);
        ({ show_53(LvalueRef::bind(c.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nfunc ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(r, (std_expected_Obj_1__false___Obj_2__true__), |r| {
            temporary!(__tmp_49: Value<std_expected_Obj_1__false___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<FnPtr<fn(Ptr< Obj_1__false_ > ,RvalueRef<Obj_1__false_ >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = temporary!(
                    __tmp_49,
                    std_expected_Obj_1__false___Obj_2__true__::constructor_3(
                        __tmp_49.as_pointer(),
                        LvalueRef::bind(a.as_pointer())
                    )
                );
                temporary!(
                    __tmp_50 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>),
                    >::new(
                        |__return: Ptr<Obj_1__false_>, t: RvalueRef<Obj_1__false_>| {
                            {
                                let t = t.as_pointer();
                                Obj_1__false_::constructor_1(
                                    __return.clone(),
                                    (t.with(|__s| __s.v) + 1),
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_56_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_50.as_pointer() ) , )
            })
        });
        ({ show_53(LvalueRef::bind(r.as_pointer())) });
        object!(s, (std_expected_Obj_1__false___Obj_2__true__), |s| {
            temporary!(__tmp_51: Value<FnPtr<fn(Ptr< Obj_2__true_ > ,LvalueRef<Const<Obj_2__true_ >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_51 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>),
                    >::new(
                        |__return: Ptr<Obj_2__true_>, e: LvalueRef<Const<Obj_2__true_>>| {
                            {
                                let e = e.const_cast();
                                Obj_2__true_::constructor_1(
                                    __return.clone(),
                                    (e.with(|__s| __s.v) * 2),
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(b .as_pointer() ) , s.clone() , RvalueRef ::bind ( __tmp_51.as_pointer() ) , )
            })
        });
        ({ show_53(LvalueRef::bind(s.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nend ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn run_57() {
    {
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"== ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((true)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((false)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(a, (std_expected_Obj_1__true___Obj_2__false__), |a| {
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
            a.clone(),
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(b, (std_expected_Obj_1__true___Obj_2__false__), |b| {
        temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_3(
            b.clone(),
            unexpect_20.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(6)))),
        )
    });
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\ncopy ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
        ({ show_54(LvalueRef::bind(d.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nassign ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        assign!(c = b);
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
        assign!(c = a);
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
        assign!(c = a);
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nmove ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        assign!(c = RvalueRef(d));
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
        ({ show_54(LvalueRef::bind(d.as_pointer())) });
        {
            temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<std_expected_Obj_1__true___Obj_2__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_54,
                    std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
                        __tmp_54.as_pointer(),
                        Tag::new(),
                        RvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(8))))
                    )
                );
                assign!(c = RvalueRef(__tmp_54))
            })
        };
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nswap ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                b.as_pointer()
            ))
        );
        ({
            std_expected_Obj_1__true___Obj_2__false__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        });
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
        ({ show_54(LvalueRef::bind(d.as_pointer())) });
        ({
            std_expected_Obj_1__true___Obj_2__false__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        });
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
        ({ show_54(LvalueRef::bind(d.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nthrow ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(
                a.as_pointer()
            ))
        );
        budget_51.with(|rc| *rc.borrow_mut() = 0);
        match ::libcc2rs::catch::<()>(&["St9exception"], || {
            assign!(c = b);
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"ok ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                    let e: Ptr<std_exception> = (__thrown).clone();
                    {
                        {
                            let mut __tmp_56 =
                                { ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) }) };
                            let __bytes = (__tmp_56).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                        {
                            let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        budget_51.with(|rc| *rc.borrow_mut() = 100);
        ({ show_54(LvalueRef::bind(c.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nfunc ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(r, (std_expected_Obj_1__true___Obj_2__false__), |r| {
            temporary!(__tmp_57: Value<std_expected_Obj_1__true___Obj_2__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<FnPtr<fn(Ptr< Obj_1__true_ > ,RvalueRef<Obj_1__true_ >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = temporary!(
                    __tmp_57,
                    std_expected_Obj_1__true___Obj_2__false__::constructor_3(
                        __tmp_57.as_pointer(),
                        LvalueRef::bind(a.as_pointer())
                    )
                );
                temporary!(
                    __tmp_58 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>),
                    >::new(
                        |__return: Ptr<Obj_1__true_>, t: RvalueRef<Obj_1__true_>| {
                            {
                                let t = t.as_pointer();
                                Obj_1__true_::constructor_1(
                                    __return.clone(),
                                    (t.with(|__s| __s.v) + 1),
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_56_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_58.as_pointer() ) , )
            })
        });
        ({ show_54(LvalueRef::bind(r.as_pointer())) });
        object!(s, (std_expected_Obj_1__true___Obj_2__false__), |s| {
            temporary!(__tmp_59: Value<FnPtr<fn(Ptr< Obj_2__false_ > ,LvalueRef<Const<Obj_2__false_ >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_59 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>),
                    >::new(
                        |__return: Ptr<Obj_2__false_>, e: LvalueRef<Const<Obj_2__false_>>| {
                            {
                                let e = e.const_cast();
                                Obj_2__false_::constructor_1(
                                    __return.clone(),
                                    (e.with(|__s| __s.v) * 2),
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(b .as_pointer() ) , s.clone() , RvalueRef ::bind ( __tmp_59.as_pointer() ) , )
            })
        });
        ({ show_54(LvalueRef::bind(s.as_pointer())) });
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nend ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ run_55() });
    ({ run_56() });
    ({ run_57() });
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    0
}
impl Constructor<(RvalueRef<Self>,)> for Obj_1__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Obj_1__true_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_2__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Obj_2__true_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_1__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Obj_1__false_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_2__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Obj_2__false_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = copies__6.with(|_| ());
    let _ = moves__9.with(|_| ());
    let _ = copy_assigns__12.with(|_| ());
    let _ = move_assigns__17.with(|_| ());
    let _ = copies__25.with(|_| ());
    let _ = moves__27.with(|_| ());
    let _ = copy_assigns__29.with(|_| ());
    let _ = move_assigns__32.with(|_| ());
    let _ = copies__38.with(|_| ());
    let _ = moves__40.with(|_| ());
    let _ = copy_assigns__42.with(|_| ());
    let _ = move_assigns__45.with(|_| ());
    let _ = unexpect_20.with(|_| ());
    let _ = budget_51.with(|_| ());
}
