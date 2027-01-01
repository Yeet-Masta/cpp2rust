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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn __cpp2rust_construct_2(
    object: LvalueRef<Obj_1__true_>,
    args: LvalueRef<Const<Obj_1__true_>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_3((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_4(
    object: LvalueRef<Obj_2__true_>,
    args: LvalueRef<Const<Obj_2__true_>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_5((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_6(object: LvalueRef<Obj_1__true_>, args: RvalueRef<Obj_1__true_>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_7((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_8(object: LvalueRef<Obj_2__true_>, args: RvalueRef<Obj_2__true_>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_9((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_10(
    object: LvalueRef<Obj_1__false_>,
    args: LvalueRef<Const<Obj_1__false_>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_11((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_12(object: LvalueRef<Obj_1__false_>, args: RvalueRef<Obj_1__false_>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_13((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_14(
    object: LvalueRef<Obj_2__false_>,
    args: LvalueRef<Const<Obj_2__false_>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_15((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_16(object: LvalueRef<Obj_2__false_>, args: RvalueRef<Obj_2__false_>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_17((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __invoke_18(
    __return: Ptr<Obj_1__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), RvalueRef::bind((args).clone()))
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_19(
    __return: Ptr<Obj_2__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), LvalueRef::bind((args).clone()))
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_20(
    __return: Ptr<Obj_1__false_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>)>>,
    args: RvalueRef<Obj_1__false_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), RvalueRef::bind((args).clone()))
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_21(
    __return: Ptr<Obj_2__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), LvalueRef::bind((args).clone()))
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_22(
    __return: Ptr<Obj_1__true_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), RvalueRef::bind((args).clone()))
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_23(
    __return: Ptr<Obj_2__false_>,
    f: RvalueRef<FnPtr<fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>)>>,
    args: LvalueRef<Obj_2__false_>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .call(__return.clone(), LvalueRef::bind((args).clone()))
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_10_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_4_3(
            field_ptr!(this, __base),
            unexpect_24.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_12_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_4_4(
            field_ptr!(this, __base),
            unexpect_24.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_14_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_3_5(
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
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_15_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_5_6(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((error).clone()),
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
    static trivial__26: Value<bool> = Rc::new(RefCell::new((false) && (false)));
);
thread_local!(
    static copies__29: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__32: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__35: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__40: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_expected_Obj_1__true___Obj_2__true__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_,
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) {
        let other = other.const_cast();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_1(
            field_ptr!(this, __base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        if { std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((other).clone())) }
        {
            {
                std_expected_Obj_1__true___Obj_2__true__::construct_value_61_const_struct_Obj_1__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_25::value_(field_ptr!(field_ptr!(other , __base) , anon_25) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_Obj_1__true___Obj_2__true__::construct_error_62_const_struct_Obj_2__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_25::error_(field_ptr!(field_ptr!(other , __base) , anon_25) ) ).clone() ) , )
            };
        }
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_expected_Obj_1__true___Obj_2__true__>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) })
            && ({
                std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
                    (other).clone(),
                ))
            })
        {
            swap(
                ((anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25))).clone())
                    .bind_lvalue(),
                ((anon_25::value_(field_ptr!(field_ptr!(other, __base), anon_25))).clone())
                    .bind_lvalue(),
            );
        } else if (!({
            std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone()))
        })) && (!({
            std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((other).clone()))
        })) {
            swap(
                ((anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25))).clone())
                    .bind_lvalue(),
                ((anon_25::error_(field_ptr!(field_ptr!(other, __base), anon_25))).clone())
                    .bind_lvalue(),
            );
        } else if !({
            std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone()))
        }) {
            {
                std_expected_Obj_1__true___Obj_2__true__::swap(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            };
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(
                    (anon_25::error_(field_ptr!(field_ptr!(other, __base), anon_25))).clone()
                ))
            );
            {
                std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind((other).clone()))
            };
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    std_expected_Obj_1__true___Obj_2__true__::construct_value_61_struct_Obj_1__true_(
                        LvalueRef::bind((other).clone()),
                        RvalueRef::bind(
                            (anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25)))
                                .clone(),
                        ),
                    )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
            };
            {
                std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(error.as_pointer()),
                )
            };
        }
    }
    pub fn operator_arrow_25(this: LvalueRef<Const<Self>>) -> Ptr<Obj_1__true_> {
        let this = this.const_cast();
        return (anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25))).clone();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
        );
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut state: std_cpp2rust_expected_state = field!(field!(this, __base), state_).read();
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_none);
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            {
                <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ))
            };
        } else {
            {
                <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ))
            };
        }
    }
    pub fn transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_Obj_1__true___Obj_2__true__::constructor_10_2(
                __return.clone(),
                in_place_0.with(|rc| *rc.borrow()),
                LvalueRef::bind(
                    (anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_15_6(
            __return.clone(),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(
                (anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
            ),
        );
        return;
    }
    pub fn transform_55_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_Obj_1__true___Obj_2__true__::constructor_14_5(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(
                    (anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_4(
            __return.clone(),
            unexpect_24.with(|rc| *rc.borrow()),
            RvalueRef::bind(
                (anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
            ),
        );
        return;
    }
    fn construct_value_61_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_2(
                LvalueRef::bind(
                    (anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_value_61_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_6(
                LvalueRef::bind(
                    (anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_4(
                LvalueRef::bind(
                    (anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn construct_error_62_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_8(
                LvalueRef::bind(
                    (anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn assign_value_64_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        if { std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            assign!(*anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25)) = value);
        } else {
            {
                object!(
                    object,
                    Obj_1__true_::constructor_2(LvalueRef::bind((value).clone()))
                );
                {
                    std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
                };
                {
                    std_expected_Obj_1__true___Obj_2__true__::construct_value_61_struct_Obj_1__true_(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(object.as_pointer()),
                    )
                };
            }
        }
    }
    fn assign_value_64_struct_Obj_1__true_(this: LvalueRef<Self>, value: RvalueRef<Obj_1__true_>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if { std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            assign!(
                *anon_25::value_(field_ptr!(field_ptr!(this, __base), anon_25)) = RvalueRef(value)
            );
        } else {
            {
                std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
            };
            {
                std_expected_Obj_1__true___Obj_2__true__::construct_value_61_struct_Obj_1__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
    }
    fn assign_error_65_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_pointer();
        let error = error.const_cast();
        if !({ std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) })
        {
            assign!(*anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25)) = error);
        } else {
            {
                object!(
                    object,
                    Obj_2__true_::constructor_2(LvalueRef::bind((error).clone()))
                );
                {
                    std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
                };
                {
                    std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(object.as_pointer()),
                    )
                };
            }
        }
    }
    fn assign_error_65_struct_Obj_2__true_(this: LvalueRef<Self>, error: RvalueRef<Obj_2__true_>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !({ std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) })
        {
            assign!(
                *anon_25::error_(field_ptr!(field_ptr!(this, __base), anon_25)) = RvalueRef(error)
            );
        } else {
            {
                std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
            };
            {
                std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((error).clone()),
                )
            };
        }
    }
}
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__true__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__true__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if { std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((other).clone())) }
        {
            {
                std_expected_Obj_1__true___Obj_2__true__::assign_value_64_const_struct_Obj_1__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_25::value_(field_ptr!(field_ptr!(other , __base) , anon_25) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_Obj_1__true___Obj_2__true__::assign_error_65_const_struct_Obj_2__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_25::error_(field_ptr!(field_ptr!(other , __base) , anon_25) ) ).clone() ) , )
            };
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
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if { std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((other).clone())) }
        {
            {
                std_expected_Obj_1__true___Obj_2__true__::assign_value_64_struct_Obj_1__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_25::value_(field_ptr!(field_ptr!(other, __base), anon_25))).clone(),
                    ),
                )
            };
        } else {
            {
                std_expected_Obj_1__true___Obj_2__true__::assign_error_65_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_25::error_(field_ptr!(field_ptr!(other, __base), anon_25))).clone(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_10_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__false_>,
    ) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_4_3(
            field_ptr!(this, __base),
            unexpect_24.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_12_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_4_4(
            field_ptr!(this, __base),
            unexpect_24.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_14_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>)>>,
        args: RvalueRef<Obj_1__false_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_3_5(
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
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_15_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_5_6(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((error).clone()),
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
    static trivial__44: Value<bool> = Rc::new(RefCell::new((false) && (false)));
);
thread_local!(
    static copies__46: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__48: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__50: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((false) || (true)),
    ));
);
thread_local!(
    static move_assigns__53: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((false) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_expected_Obj_1__false___Obj_2__true__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_,
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) {
        let other = other.const_cast();
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_1(
            field_ptr!(this, __base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        if {
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind((other).clone()))
        } {
            {
                std_expected_Obj_1__false___Obj_2__true__::construct_value_61_const_struct_Obj_1__false__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_43::value_(field_ptr!(field_ptr!(other , __base) , anon_43) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_Obj_1__false___Obj_2__true__::construct_error_62_const_struct_Obj_2__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_43::error_(field_ptr!(field_ptr!(other , __base) , anon_43) ) ).clone() ) , )
            };
        }
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__false___Obj_2__true__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) })
            && ({
                std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
                    (other).clone(),
                ))
            })
        {
            swap(
                ((anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone())
                    .bind_lvalue(),
                ((anon_43::value_(field_ptr!(field_ptr!(other, __base), anon_43))).clone())
                    .bind_lvalue(),
            );
        } else if (!({
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone()))
        })) && (!({
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind((other).clone()))
        })) {
            swap(
                ((anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone())
                    .bind_lvalue(),
                ((anon_43::error_(field_ptr!(field_ptr!(other, __base), anon_43))).clone())
                    .bind_lvalue(),
            );
        } else if !({
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone()))
        }) {
            {
                std_expected_Obj_1__false___Obj_2__true__::swap(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            };
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(
                    (anon_43::error_(field_ptr!(field_ptr!(other, __base), anon_43))).clone()
                ))
            );
            {
                std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind((other).clone()))
            };
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    std_expected_Obj_1__false___Obj_2__true__::construct_value_61_struct_Obj_1__false_ ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( (anon_43::value_(field_ptr!(field_ptr!(this , __base) , anon_43) ) ).clone() ) , )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
            };
            {
                std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(error.as_pointer()),
                )
            };
        }
    }
    pub fn operator_arrow_25(this: LvalueRef<Const<Self>>) -> Ptr<Obj_1__false_> {
        let this = this.const_cast();
        return (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
        );
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut state: std_cpp2rust_expected_state = field!(field!(this, __base), state_).read();
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_none);
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            {
                <Obj_1__false_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ))
            };
        } else {
            {
                <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ))
            };
        }
    }
    pub fn transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__false___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_Obj_1__false___Obj_2__true__::constructor_10_2(
                __return.clone(),
                in_place_0.with(|rc| *rc.borrow()),
                LvalueRef::bind(
                    (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_15_6(
            __return.clone(),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(
                (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
            ),
        );
        return;
    }
    pub fn transform_55_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__false___Obj_2__true__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_Obj_1__false___Obj_2__true__::constructor_14_5(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(
                    (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_4(
            __return.clone(),
            unexpect_24.with(|rc| *rc.borrow()),
            RvalueRef::bind(
                (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
            ),
        );
        return;
    }
    fn construct_value_61_const_struct_Obj_1__false__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_1__false_>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_10(
                LvalueRef::bind(
                    (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_value_61_struct_Obj_1__false_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_1__false_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_12(
                LvalueRef::bind(
                    (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_4(
                LvalueRef::bind(
                    (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn construct_error_62_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_8(
                LvalueRef::bind(
                    (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn assign_value_64_const_struct_Obj_1__false__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Obj_1__false_>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        if { std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            assign!(*anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43)) = value);
        } else {
            {
                object!(
                    saved,
                    Obj_2__true_::constructor_3(RvalueRef::bind(
                        (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone()
                    ))
                );
                {
                    std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
                };
                match ::libcc2rs::catch::<()>(&["..."], || {
                    {
                        std_expected_Obj_1__false___Obj_2__true__::construct_value_61_const_struct_Obj_1__false__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( saved .as_pointer() ) , )
                        };
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
    fn assign_value_64_struct_Obj_1__false_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__false_>,
    ) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if { std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone())) } {
            assign!(
                *anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43)) = RvalueRef(value)
            );
        } else {
            {
                object!(
                    saved,
                    Obj_2__true_::constructor_3(RvalueRef::bind(
                        (anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43))).clone()
                    ))
                );
                {
                    std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
                };
                match ::libcc2rs::catch::<()>(&["..."], || {
                    {
                        std_expected_Obj_1__false___Obj_2__true__::construct_value_61_struct_Obj_1__false_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( saved .as_pointer() ) , )
                        };
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
    fn assign_error_65_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_pointer();
        let error = error.const_cast();
        if !({
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone()))
        }) {
            assign!(*anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43)) = error);
        } else {
            {
                object!(
                    object,
                    Obj_2__true_::constructor_2(LvalueRef::bind((error).clone()))
                );
                {
                    std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
                };
                {
                    std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
    fn assign_error_65_struct_Obj_2__true_(this: LvalueRef<Self>, error: RvalueRef<Obj_2__true_>) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !({
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(this.clone()))
        }) {
            assign!(
                *anon_43::error_(field_ptr!(field_ptr!(this, __base), anon_43)) = RvalueRef(error)
            );
        } else {
            {
                std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this.clone()))
            };
            {
                std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((error).clone()),
                )
            };
        }
    }
}
impl CopyAssignable for std_expected_Obj_1__false___Obj_2__true__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__false___Obj_2__true__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if {
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind((other).clone()))
        } {
            {
                std_expected_Obj_1__false___Obj_2__true__::assign_value_64_const_struct_Obj_1__false__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_43::value_(field_ptr!(field_ptr!(other , __base) , anon_43) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_Obj_1__false___Obj_2__true__::assign_error_65_const_struct_Obj_2__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_43::error_(field_ptr!(field_ptr!(other , __base) , anon_43) ) ).clone() ) , )
            };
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
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if {
            std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind((other).clone()))
        } {
            {
                std_expected_Obj_1__false___Obj_2__true__::assign_value_64_struct_Obj_1__false_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_43::value_(field_ptr!(field_ptr!(other, __base), anon_43))).clone(),
                    ),
                )
            };
        } else {
            {
                std_expected_Obj_1__false___Obj_2__true__::assign_error_65_struct_Obj_2__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_43::error_(field_ptr!(field_ptr!(other, __base), anon_43))).clone(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_10_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_10_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_12_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_4_3(
            field_ptr!(this, __base),
            unexpect_24.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_12_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_4_4(
            field_ptr!(this, __base),
            unexpect_24.with(|rc| *rc.borrow()),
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
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_14_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_3_5(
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
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_15_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>)>>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_5_6(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((error).clone()),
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
    static trivial__56: Value<bool> = Rc::new(RefCell::new((false) && (false)));
);
thread_local!(
    static copies__58: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__60: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__62: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (false)),
    ));
);
thread_local!(
    static move_assigns__65: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (false)),
    ));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_expected_Obj_1__true___Obj_2__false__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_,
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) {
        let other = other.const_cast();
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_1(
            field_ptr!(this, __base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        if {
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind((other).clone()))
        } {
            {
                std_expected_Obj_1__true___Obj_2__false__::construct_value_61_const_struct_Obj_1__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_55::value_(field_ptr!(field_ptr!(other , __base) , anon_55) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_Obj_1__true___Obj_2__false__::construct_error_62_const_struct_Obj_2__false__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_55::error_(field_ptr!(field_ptr!(other , __base) , anon_55) ) ).clone() ) , )
            };
        }
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__true___Obj_2__false__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone())) })
            && ({
                std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
                    (other).clone(),
                ))
            })
        {
            swap(
                ((anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone())
                    .bind_lvalue(),
                ((anon_55::value_(field_ptr!(field_ptr!(other, __base), anon_55))).clone())
                    .bind_lvalue(),
            );
        } else if (!({
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone()))
        })) && (!({
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind((other).clone()))
        })) {
            swap(
                ((anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55))).clone())
                    .bind_lvalue(),
                ((anon_55::error_(field_ptr!(field_ptr!(other, __base), anon_55))).clone())
                    .bind_lvalue(),
            );
        } else if !({
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone()))
        }) {
            {
                std_expected_Obj_1__true___Obj_2__false__::swap(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            };
        } else {
            object!(
                value,
                Obj_1__true_::constructor_3(RvalueRef::bind(
                    (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone()
                ))
            );
            {
                std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this.clone()))
            };
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    std_expected_Obj_1__true___Obj_2__false__::construct_error_62_struct_Obj_2__false_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_55::error_(field_ptr!(field_ptr!(other , __base) , anon_55) ) ).clone() ) , )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind((other).clone()))
            };
            {
                std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_(
                    LvalueRef::bind((other).clone()),
                    RvalueRef::bind(value.as_pointer()),
                )
            };
        }
    }
    pub fn operator_arrow_25(this: LvalueRef<Const<Self>>) -> Ptr<Obj_1__true_> {
        let this = this.const_cast();
        return (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__false_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
        );
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut state: std_cpp2rust_expected_state = field!(field!(this, __base), state_).read();
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_none);
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            {
                <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ))
            };
        } else {
            {
                <Obj_2__false_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ))
            };
        }
    }
    pub fn transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__false__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_Obj_1__true___Obj_2__false__::constructor_10_2(
                __return.clone(),
                in_place_0.with(|rc| *rc.borrow()),
                LvalueRef::bind(
                    (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_15_6(
            __return.clone(),
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(
                (anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
            ),
        );
        return;
    }
    pub fn transform_55_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: Ptr<std_expected_Obj_1__true___Obj_2__false__>,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if { std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone())) } {
            std_expected_Obj_1__true___Obj_2__false__::constructor_14_5(
                __return.clone(),
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind(
                    (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_4(
            __return.clone(),
            unexpect_24.with(|rc| *rc.borrow()),
            RvalueRef::bind(
                (anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
            ),
        );
        return;
    }
    fn construct_value_61_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_2(
                LvalueRef::bind(
                    (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_value_61_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_6(
                LvalueRef::bind(
                    (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_const_struct_Obj_2__false__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_2__false_>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_14(
                LvalueRef::bind(
                    (anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn construct_error_62_struct_Obj_2__false_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_16(
                LvalueRef::bind(
                    (anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn assign_value_64_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        if { std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone())) } {
            assign!(*anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55)) = value);
        } else {
            {
                object!(
                    object,
                    Obj_1__true_::constructor_2(LvalueRef::bind((value).clone()))
                );
                {
                    std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this.clone()))
                };
                {
                    std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
    fn assign_value_64_struct_Obj_1__true_(this: LvalueRef<Self>, value: RvalueRef<Obj_1__true_>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if { std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone())) } {
            assign!(
                *anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55)) = RvalueRef(value)
            );
        } else {
            {
                std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this.clone()))
            };
            {
                std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
    }
    fn assign_error_65_const_struct_Obj_2__false__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Obj_2__false_>>,
    ) {
        let this = this.as_pointer();
        let error = error.const_cast();
        if !({
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone()))
        }) {
            assign!(*anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55)) = error);
        } else {
            {
                object!(
                    saved,
                    Obj_1__true_::constructor_3(RvalueRef::bind(
                        (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone()
                    ))
                );
                {
                    std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this.clone()))
                };
                match ::libcc2rs::catch::<()>(&["..."], || {
                    {
                        std_expected_Obj_1__true___Obj_2__false__::construct_error_62_const_struct_Obj_2__false__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (error ).clone() ) , )
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( saved .as_pointer() ) , )
                        };
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
    fn assign_error_65_struct_Obj_2__false_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__false_>,
    ) {
        let this = this.as_pointer();
        let error = error.as_pointer();
        if !({
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(this.clone()))
        }) {
            assign!(
                *anon_55::error_(field_ptr!(field_ptr!(this, __base), anon_55)) = RvalueRef(error)
            );
        } else {
            {
                object!(
                    saved,
                    Obj_1__true_::constructor_3(RvalueRef::bind(
                        (anon_55::value_(field_ptr!(field_ptr!(this, __base), anon_55))).clone()
                    ))
                );
                {
                    std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this.clone()))
                };
                match ::libcc2rs::catch::<()>(&["..."], || {
                    {
                        std_expected_Obj_1__true___Obj_2__false__::construct_error_62_struct_Obj_2__false_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (error ).clone() ) , )
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( saved .as_pointer() ) , )
                        };
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
}
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__false__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__false__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if {
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind((other).clone()))
        } {
            {
                std_expected_Obj_1__true___Obj_2__false__::assign_value_64_const_struct_Obj_1__true__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_55::value_(field_ptr!(field_ptr!(other , __base) , anon_55) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_Obj_1__true___Obj_2__false__::assign_error_65_const_struct_Obj_2__false__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_55::error_(field_ptr!(field_ptr!(other , __base) , anon_55) ) ).clone() ) , )
            };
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
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if {
            std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind((other).clone()))
        } {
            {
                std_expected_Obj_1__true___Obj_2__false__::assign_value_64_struct_Obj_1__true_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_55::value_(field_ptr!(field_ptr!(other, __base), anon_55))).clone(),
                    ),
                )
            };
        } else {
            {
                std_expected_Obj_1__true___Obj_2__false__::assign_error_65_struct_Obj_2__false_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_55::error_(field_ptr!(field_ptr!(other, __base), anon_55))).clone(),
                    ),
                )
            };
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
thread_local!(
    pub static unexpect_24: Value<std_unexpect_t> =
        Rc::new(RefCell::new(<std_unexpect_t>::default()));
);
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
    pub static cpp2rust_is_trivial_in_expected_27: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_28: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_45: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_57: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_25).write(<anon_25 as ZeroInitialization>::zero_init());
        Obj_1__true_::constructor_1(anon_25::value_(field_ptr!(this, anon_25)), args.read());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_25).write(<anon_25 as ZeroInitialization>::zero_init());
        Obj_1__true_::constructor_2(
            anon_25::value_(field_ptr!(this, anon_25)),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub fn constructor_3_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, anon_25).write(<anon_25 as ZeroInitialization>::zero_init());
        {
            __invoke_18(
                anon_25::value_(field_ptr!(this, anon_25)),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub fn constructor_4_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_25).write(<anon_25 as ZeroInitialization>::zero_init());
        Obj_2__true_::constructor_1(anon_25::error_(field_ptr!(this, anon_25)), args.read());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_25).write(<anon_25 as ZeroInitialization>::zero_init());
        Obj_2__true_::constructor_3(
            anon_25::error_(field_ptr!(this, anon_25)),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub fn constructor_5_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        field!(this, anon_25).write(<anon_25 as ZeroInitialization>::zero_init());
        {
            __invoke_19(
                anon_25::error_(field_ptr!(this, anon_25)),
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((error).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(4)]
pub struct anon_25 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub value_: Obj_1__true_,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub error_: Obj_2__true_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl anon_25 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Obj_1__true_> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, value_)
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Obj_2__true_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, error_)
    }
}
impl Default for anon_25 {
    fn default() -> Self {
        <anon_25 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_25: anon_25,
    #[offset(4)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_25).write({
            let __u: Value<anon_25> =
                Rc::new(RefCell::new(<anon_25 as ZeroInitialization>::zero_init()));
            anon_25::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible for std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32)
        {
            {
                <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_25::value_(field_ptr!(this, anon_25))).clone(),
                ))
            };
        } else if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            {
                <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_25::error_(field_ptr!(this, anon_25))).clone(),
                ))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_25)));
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_43).write(<anon_43 as ZeroInitialization>::zero_init());
        Obj_1__false_::constructor_1(anon_43::value_(field_ptr!(this, anon_43)), args.read());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__false_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_43).write(<anon_43 as ZeroInitialization>::zero_init());
        Obj_1__false_::constructor_2(
            anon_43::value_(field_ptr!(this, anon_43)),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub fn constructor_3_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__false_>, RvalueRef<Obj_1__false_>)>>,
        args: RvalueRef<Obj_1__false_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, anon_43).write(<anon_43 as ZeroInitialization>::zero_init());
        {
            __invoke_20(
                anon_43::value_(field_ptr!(this, anon_43)),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub fn constructor_4_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_43).write(<anon_43 as ZeroInitialization>::zero_init());
        Obj_2__true_::constructor_1(anon_43::error_(field_ptr!(this, anon_43)), args.read());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_43).write(<anon_43 as ZeroInitialization>::zero_init());
        Obj_2__true_::constructor_3(
            anon_43::error_(field_ptr!(this, anon_43)),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub fn constructor_5_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        field!(this, anon_43).write(<anon_43 as ZeroInitialization>::zero_init());
        {
            __invoke_21(
                anon_43::error_(field_ptr!(this, anon_43)),
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((error).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(4)]
pub struct anon_43 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub value_: Obj_1__false_,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub error_: Obj_2__true_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl anon_43 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Obj_1__false_> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, value_)
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Obj_2__true_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, error_)
    }
}
impl Default for anon_43 {
    fn default() -> Self {
        <anon_43 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_43: anon_43,
    #[offset(4)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_43).write({
            let __u: Value<anon_43> =
                Rc::new(RefCell::new(<anon_43 as ZeroInitialization>::zero_init()));
            anon_43::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible for std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32)
        {
            {
                <Obj_1__false_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_43::value_(field_ptr!(this, anon_43))).clone(),
                ))
            };
        } else if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            {
                <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_43::error_(field_ptr!(this, anon_43))).clone(),
                ))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_55).write(<anon_55 as ZeroInitialization>::zero_init());
        Obj_1__true_::constructor_1(anon_55::value_(field_ptr!(this, anon_55)), args.read());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_55).write(<anon_55 as ZeroInitialization>::zero_init());
        Obj_1__true_::constructor_2(
            anon_55::value_(field_ptr!(this, anon_55)),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub fn constructor_3_5(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_1__true_>, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, anon_55).write(<anon_55 as ZeroInitialization>::zero_init());
        {
            __invoke_22(
                anon_55::value_(field_ptr!(this, anon_55)),
                RvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub fn constructor_4_3(this: Ptr<Self>, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_55).write(<anon_55 as ZeroInitialization>::zero_init());
        Obj_2__false_::constructor_1(anon_55::error_(field_ptr!(this, anon_55)), args.read());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_55).write(<anon_55 as ZeroInitialization>::zero_init());
        Obj_2__false_::constructor_3(
            anon_55::error_(field_ptr!(this, anon_55)),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub fn constructor_5_6(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>)>>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let f = f.as_pointer();
        let error = error.as_pointer();
        field!(this, anon_55).write(<anon_55 as ZeroInitialization>::zero_init());
        {
            __invoke_23(
                anon_55::error_(field_ptr!(this, anon_55)),
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((error).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(4)]
pub struct anon_55 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub value_: Obj_1__true_,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub error_: Obj_2__false_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl anon_55 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Obj_1__true_> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, value_)
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Obj_2__false_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, error_)
    }
}
impl Default for anon_55 {
    fn default() -> Self {
        <anon_55 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_55: anon_55,
    #[offset(4)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_55).write({
            let __u: Value<anon_55> =
                Rc::new(RefCell::new(<anon_55 as ZeroInitialization>::zero_init()));
            anon_55::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
            }
        });
        field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible for std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32)
        {
            {
                <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_55::value_(field_ptr!(this, anon_55))).clone(),
                ))
            };
        } else if (field!(this, state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            {
                <Obj_2__false_ as Destructible>::destroy(LvalueRef::bind(
                    (anon_55::error_(field_ptr!(this, anon_55))).clone(),
                ))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_55)));
    }
}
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
#[derive(CppRecord, Memberwise)]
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
        return field_ref!(this, __what).decay();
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
impl Destructible for std_runtime_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static budget_88: Value<i32> = Rc::new(RefCell::new(100));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_0 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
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
        field!(this, v).write(field!(o, v).read());
        if (*(*budget_88.with(Value::clone).borrow_mut()).prefix_dec()) < 0 {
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_1 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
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
        field!(this, v).write(field!(o, v).read());
        {}
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_2 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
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
        field!(this, v).write(field!(o, v).read());
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_3 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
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
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_4 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_5 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_6 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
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
        field!(this, v).write(field!(o, v).read());
        if (*(*budget_88.with(Value::clone).borrow_mut()).prefix_dec()) < 0 {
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_7 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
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
        field!(this, v).write(field!(o, v).read());
        {}
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_8 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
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
        field!(this, v).write(field!(o, v).read());
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_9 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_9));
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
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_10 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_10));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_11 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_12 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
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
        field!(this, v).write(field!(o, v).read());
        if (*(*budget_88.with(Value::clone).borrow_mut()).prefix_dec()) < 0 {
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_13 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_13));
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
        field!(this, v).write(field!(o, v).read());
        if (!(false)) && ((*(*budget_88.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_14 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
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
        field!(this, v).write(field!(o, v).read());
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_15 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_15));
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
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_16 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_16));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_17 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_17));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_18 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_18));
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
        field!(this, v).write(field!(o, v).read());
        if (*(*budget_88.with(Value::clone).borrow_mut()).prefix_dec()) < 0 {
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_19 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_19));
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
        field!(this, v).write(field!(o, v).read());
        if (!(false)) && ((*(*budget_88.with(Value::clone).borrow_mut()).prefix_dec()) < 0) {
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_20 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_20));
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
        field!(this, v).write(field!(o, v).read());
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_21 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_21));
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
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(0);
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"<")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_22 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_22));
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
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(2));
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    }
                };
                {
                    let mut __tmp_23 = { field!(this, v).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_23));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn show_89(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>) {
    let x = x.const_cast();
    if { std_expected_Obj_1__true___Obj_2__true__::to_bool(LvalueRef::bind((x).clone())) } {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[v")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    field!(
                        {
                            std_expected_Obj_1__true___Obj_2__true__::operator_arrow_25(
                                LvalueRef::bind((x).clone()),
                            )
                        },
                        v
                    )
                    .read()
                },
            ) {
                (__tmp_24, mut __tmp_25) => {
                    __tmp_24.with_mut(|__v: &mut Stream| __v.put(__tmp_25));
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
                    field!(
                        ({
                            std_expected_Obj_1__true___Obj_2__true__::error_37(LvalueRef::bind(
                                (x).clone(),
                            ))
                        })
                        .const_cast(),
                        v
                    )
                    .read()
                },
            ) {
                (__tmp_26, mut __tmp_27) => {
                    __tmp_26.with_mut(|__v: &mut Stream| __v.put(__tmp_27));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn show_90(x: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>) {
    let x = x.const_cast();
    if { std_expected_Obj_1__false___Obj_2__true__::to_bool(LvalueRef::bind((x).clone())) } {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[v")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    field!(
                        {
                            std_expected_Obj_1__false___Obj_2__true__::operator_arrow_25(
                                LvalueRef::bind((x).clone()),
                            )
                        },
                        v
                    )
                    .read()
                },
            ) {
                (__tmp_28, mut __tmp_29) => {
                    __tmp_28.with_mut(|__v: &mut Stream| __v.put(__tmp_29));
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
                    field!(
                        ({
                            std_expected_Obj_1__false___Obj_2__true__::error_37(LvalueRef::bind(
                                (x).clone(),
                            ))
                        })
                        .const_cast(),
                        v
                    )
                    .read()
                },
            ) {
                (__tmp_30, mut __tmp_31) => {
                    __tmp_30.with_mut(|__v: &mut Stream| __v.put(__tmp_31));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn show_91(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>) {
    let x = x.const_cast();
    if { std_expected_Obj_1__true___Obj_2__false__::to_bool(LvalueRef::bind((x).clone())) } {
        {
            match (
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"[v")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    libcc2rs::cout()
                },
                {
                    field!(
                        {
                            std_expected_Obj_1__true___Obj_2__false__::operator_arrow_25(
                                LvalueRef::bind((x).clone()),
                            )
                        },
                        v
                    )
                    .read()
                },
            ) {
                (__tmp_32, mut __tmp_33) => {
                    __tmp_32.with_mut(|__v: &mut Stream| __v.put(__tmp_33));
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
                    field!(
                        ({
                            std_expected_Obj_1__true___Obj_2__false__::error_37(LvalueRef::bind(
                                (x).clone(),
                            ))
                        })
                        .const_cast(),
                        v
                    )
                    .read()
                },
            ) {
                (__tmp_34, mut __tmp_35) => {
                    __tmp_34.with_mut(|__v: &mut Stream| __v.put(__tmp_35));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"] ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
}
pub fn run_92() {
    {
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"== ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(true));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(true));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(a, std_expected_Obj_1__true___Obj_2__true__, |a| {
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
            a.clone(),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(b, std_expected_Obj_1__true___Obj_2__true__, |b| {
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_3(
            b.clone(),
            unexpect_24.with(|rc| *rc.borrow()),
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
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_89(LvalueRef::bind(d.as_pointer()))
        };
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
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
        assign!(c = a);
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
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
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_89(LvalueRef::bind(d.as_pointer()))
        };
        {
            temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<std_expected_Obj_1__true___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_38,
                    std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
                        __tmp_38.as_pointer(),
                        in_place_0.with(|rc| *rc.borrow()),
                        RvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(8))))
                    )
                );
                assign!(c = RvalueRef(__tmp_38))
            }
        };
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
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
        {
            std_expected_Obj_1__true___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        };
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_89(LvalueRef::bind(d.as_pointer()))
        };
        {
            std_expected_Obj_1__true___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        };
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_89(LvalueRef::bind(d.as_pointer()))
        };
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
        budget_88.with(|rc| *rc.borrow_mut() = 0);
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
                                { { std_exception::what_virtual(LvalueRef::bind((e).clone())) } };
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
        budget_88.with(|rc| *rc.borrow_mut() = 100);
        {
            show_89(LvalueRef::bind(c.as_pointer()))
        };
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nfunc ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(r, std_expected_Obj_1__true___Obj_2__true__, |r| {
            temporary!(__tmp_41: Value<std_expected_Obj_1__true___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<FnPtr<fn(Ptr< Obj_1__true_ > ,RvalueRef<Obj_1__true_ >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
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
                                    field!(t, v).read() + 1,
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_55_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_42.as_pointer() ) , )
            }
        });
        {
            show_89(LvalueRef::bind(r.as_pointer()))
        };
        object!(s, std_expected_Obj_1__true___Obj_2__true__, |s| {
            temporary!(__tmp_43: Value<FnPtr<fn(Ptr< Obj_2__true_ > ,LvalueRef<Const<Obj_2__true_ >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = b.as_pointer();
                temporary!(
                    __tmp_43 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>),
                    >::new(
                        |__return: Ptr<Obj_2__true_>, e: LvalueRef<Const<Obj_2__true_>>| {
                            {
                                let e = e.const_cast();
                                Obj_2__true_::constructor_1(
                                    __return.clone(),
                                    field!(e, v).read() * 2,
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(__object) , s.clone() , RvalueRef ::bind ( __tmp_43.as_pointer() ) , )
            }
        });
        {
            show_89(LvalueRef::bind(s.as_pointer()))
        };
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nend ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn run_93() {
    {
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"== ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(false));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(true));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(a, std_expected_Obj_1__false___Obj_2__true__, |a| {
        temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
            a.clone(),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(b, std_expected_Obj_1__false___Obj_2__true__, |b| {
        temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_3(
            b.clone(),
            unexpect_24.with(|rc| *rc.borrow()),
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
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_90(LvalueRef::bind(d.as_pointer()))
        };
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
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
        assign!(c = a);
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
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
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_90(LvalueRef::bind(d.as_pointer()))
        };
        {
            temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<std_expected_Obj_1__false___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_46,
                    std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
                        __tmp_46.as_pointer(),
                        in_place_0.with(|rc| *rc.borrow()),
                        RvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(8))))
                    )
                );
                assign!(c = RvalueRef(__tmp_46))
            }
        };
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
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
        {
            std_expected_Obj_1__false___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        };
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_90(LvalueRef::bind(d.as_pointer()))
        };
        {
            std_expected_Obj_1__false___Obj_2__true__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        };
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_90(LvalueRef::bind(d.as_pointer()))
        };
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
        budget_88.with(|rc| *rc.borrow_mut() = 0);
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
                                { { std_exception::what_virtual(LvalueRef::bind((e).clone())) } };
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
        budget_88.with(|rc| *rc.borrow_mut() = 100);
        {
            show_90(LvalueRef::bind(c.as_pointer()))
        };
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nfunc ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(r, std_expected_Obj_1__false___Obj_2__true__, |r| {
            temporary!(__tmp_49: Value<std_expected_Obj_1__false___Obj_2__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<FnPtr<fn(Ptr< Obj_1__false_ > ,RvalueRef<Obj_1__false_ >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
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
                                    field!(t, v).read() + 1,
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_55_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_50.as_pointer() ) , )
            }
        });
        {
            show_90(LvalueRef::bind(r.as_pointer()))
        };
        object!(s, std_expected_Obj_1__false___Obj_2__true__, |s| {
            temporary!(__tmp_51: Value<FnPtr<fn(Ptr< Obj_2__true_ > ,LvalueRef<Const<Obj_2__true_ >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = b.as_pointer();
                temporary!(
                    __tmp_51 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_2__true_>, LvalueRef<Const<Obj_2__true_>>),
                    >::new(
                        |__return: Ptr<Obj_2__true_>, e: LvalueRef<Const<Obj_2__true_>>| {
                            {
                                let e = e.const_cast();
                                Obj_2__true_::constructor_1(
                                    __return.clone(),
                                    field!(e, v).read() * 2,
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(__object) , s.clone() , RvalueRef ::bind ( __tmp_51.as_pointer() ) , )
            }
        });
        {
            show_90(LvalueRef::bind(s.as_pointer()))
        };
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nend ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn run_94() {
    {
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"== ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(true));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(false));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    object!(a, std_expected_Obj_1__true___Obj_2__false__, |a| {
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
            a.clone(),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(b, std_expected_Obj_1__true___Obj_2__false__, |b| {
        temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_3(
            b.clone(),
            unexpect_24.with(|rc| *rc.borrow()),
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
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_91(LvalueRef::bind(d.as_pointer()))
        };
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
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
        assign!(c = a);
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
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
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_91(LvalueRef::bind(d.as_pointer()))
        };
        {
            temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<std_expected_Obj_1__true___Obj_2__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_54,
                    std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
                        __tmp_54.as_pointer(),
                        in_place_0.with(|rc| *rc.borrow()),
                        RvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(8))))
                    )
                );
                assign!(c = RvalueRef(__tmp_54))
            }
        };
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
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
        {
            std_expected_Obj_1__true___Obj_2__false__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        };
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_91(LvalueRef::bind(d.as_pointer()))
        };
        {
            std_expected_Obj_1__true___Obj_2__false__::swap(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        };
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
        {
            show_91(LvalueRef::bind(d.as_pointer()))
        };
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
        budget_88.with(|rc| *rc.borrow_mut() = 0);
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
                                { { std_exception::what_virtual(LvalueRef::bind((e).clone())) } };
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
        budget_88.with(|rc| *rc.borrow_mut() = 100);
        {
            show_91(LvalueRef::bind(c.as_pointer()))
        };
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\nfunc ")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        object!(r, std_expected_Obj_1__true___Obj_2__false__, |r| {
            temporary!(__tmp_57: Value<std_expected_Obj_1__true___Obj_2__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<FnPtr<fn(Ptr< Obj_1__true_ > ,RvalueRef<Obj_1__true_ >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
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
                                    field!(t, v).read() + 1,
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_55_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_58.as_pointer() ) , )
            }
        });
        {
            show_91(LvalueRef::bind(r.as_pointer()))
        };
        object!(s, std_expected_Obj_1__true___Obj_2__false__, |s| {
            temporary!(__tmp_59: Value<FnPtr<fn(Ptr< Obj_2__false_ > ,LvalueRef<Const<Obj_2__false_ >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = b.as_pointer();
                temporary!(
                    __tmp_59 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Obj_2__false_>, LvalueRef<Const<Obj_2__false_>>),
                    >::new(
                        |__return: Ptr<Obj_2__false_>, e: LvalueRef<Const<Obj_2__false_>>| {
                            {
                                let e = e.const_cast();
                                Obj_2__false_::constructor_1(
                                    __return.clone(),
                                    field!(e, v).read() * 2,
                                );
                                return;
                            }
                        }
                    )))
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(__object) , s.clone() , RvalueRef ::bind ( __tmp_59.as_pointer() ) , )
            }
        });
        {
            show_91(LvalueRef::bind(s.as_pointer()))
        };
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
    {
        run_92()
    };
    {
        run_93()
    };
    {
        run_94()
    };
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    0
}
pub fn raw_address_95(object: LvalueRef<Obj_1__true_>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_96(object: LvalueRef<Obj_2__true_>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_97(object: LvalueRef<Obj_1__false_>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_98(object: LvalueRef<Obj_2__false_>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_3(
    mut location: Ptr<Obj_1__true_>,
    args: LvalueRef<Const<Obj_1__true_>>,
) -> Ptr<Obj_1__true_> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_95(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_1__true_>();
            Obj_1__true_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_5(
    mut location: Ptr<Obj_2__true_>,
    args: LvalueRef<Const<Obj_2__true_>>,
) -> Ptr<Obj_2__true_> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_96(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_2__true_>();
            Obj_2__true_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_7(
    mut location: Ptr<Obj_1__true_>,
    args: RvalueRef<Obj_1__true_>,
) -> Ptr<Obj_1__true_> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_95(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_1__true_>();
            Obj_1__true_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_9(
    mut location: Ptr<Obj_2__true_>,
    args: RvalueRef<Obj_2__true_>,
) -> Ptr<Obj_2__true_> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_96(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_2__true_>();
            Obj_2__true_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_11(
    mut location: Ptr<Obj_1__false_>,
    args: LvalueRef<Const<Obj_1__false_>>,
) -> Ptr<Obj_1__false_> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_97(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_1__false_>();
            Obj_1__false_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_13(
    mut location: Ptr<Obj_1__false_>,
    args: RvalueRef<Obj_1__false_>,
) -> Ptr<Obj_1__false_> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_97(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_1__false_>();
            Obj_1__false_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_15(
    mut location: Ptr<Obj_2__false_>,
    args: LvalueRef<Const<Obj_2__false_>>,
) -> Ptr<Obj_2__false_> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_98(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_2__false_>();
            Obj_2__false_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_17(
    mut location: Ptr<Obj_2__false_>,
    args: RvalueRef<Obj_2__false_>,
) -> Ptr<Obj_2__false_> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_98(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Obj_2__false_>();
            Obj_2__false_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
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
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = trivial__26.with(|_| ());
    let _ = copies__29.with(|_| ());
    let _ = moves__32.with(|_| ());
    let _ = copy_assigns__35.with(|_| ());
    let _ = move_assigns__40.with(|_| ());
    let _ = trivial__44.with(|_| ());
    let _ = copies__46.with(|_| ());
    let _ = moves__48.with(|_| ());
    let _ = copy_assigns__50.with(|_| ());
    let _ = move_assigns__53.with(|_| ());
    let _ = trivial__56.with(|_| ());
    let _ = copies__58.with(|_| ());
    let _ = moves__60.with(|_| ());
    let _ = copy_assigns__62.with(|_| ());
    let _ = move_assigns__65.with(|_| ());
    let _ = unexpect_24.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_27.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_28.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_45.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_57.with(|_| ());
    let _ = budget_88.with(|_| ());
}
