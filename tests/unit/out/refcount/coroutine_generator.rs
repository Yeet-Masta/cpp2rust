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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_void_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, address_).write(AnyPtr::default());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        field!(this, address_).write(AnyPtr::default());
        return LvalueRef::bind((this).clone());
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return this.with(|__s| __s.address_.clone());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.address_.clone())).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done((this.with(|__s| __s.address_.clone())));
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        {
            std_coroutine_handle_void_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Gen_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Gen_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<Gen_promise_type>,
    ) -> std_coroutine_handle_Gen_promise_type_ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_Gen_promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn operator_assign_4(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_coroutine_handle_Gen_promise_type_> {
        let this = this.as_pointer();
        field!(this, address_).write(AnyPtr::default());
        return LvalueRef::bind((this).clone());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Gen_promise_type_ {
        let mut result: std_coroutine_handle_Gen_promise_type_ =
            <std_coroutine_handle_Gen_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return ({
            std_coroutine_handle_void_::from_address(this.with(|__s| __s.address_.clone()))
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.address_.clone())).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done((this.with(|__s| __s.address_.clone())));
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Gen_promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<Gen_promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_Gen_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Gen_promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_always {}
impl std_suspend_always {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.const_cast();
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Gen_promise_type {
    #[offset(0)]
    pub v: i32,
}
impl Gen_promise_type {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<Gen>) {
        let this = this.as_pointer();
        Gen::constructor_1(
            __return.clone(),
            ({
                std_coroutine_handle_Gen_promise_type_::from_promise(LvalueRef::bind(
                    (this).clone(),
                ))
            }),
        );
        return;
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn yield_value(this: LvalueRef<Self>, mut x: i32) -> std_suspend_always {
        let this = this.as_pointer();
        field!(this, v).write(x);
        return <std_suspend_always>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct Gen {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Gen_promise_type_,
}
impl Gen {
    pub fn constructor_1(this: Ptr<Self>, mut h: std_coroutine_handle_Gen_promise_type_) {
        field!(this, h).write((h).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<Gen>) {
        let o = o.as_pointer();
        field!(this, h).write({ temporary!(__tmp_0: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(Ptr::<()>::null().to_any() ))); exchange_0 ( LvalueRef ::bind ( field_ptr!(o , h) ) , RvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } );
    }
    pub fn next(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        ({ std_coroutine_handle_Gen_promise_type_::resume(LvalueRef::bind(field_ptr!(this, h))) });
        return !({
            std_coroutine_handle_Gen_promise_type_::done(LvalueRef::bind(field_ptr!(this, h)))
        });
    }
}
impl Destructible for Gen {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({
            std_coroutine_handle_Gen_promise_type_::to_bool(LvalueRef::bind(field_ptr!(this, h)))
        }) {
            ({
                std_coroutine_handle_Gen_promise_type_::destroy(LvalueRef::bind(field_ptr!(
                    this, h
                )))
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct T {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut n: Ptr<i8>) {
        field!(this, n).write((n).clone());
        printf!(b"+%s ", (n).clone());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"-%s ", this.with(|__s| __s.n.clone()));
    }
}
pub fn g_1(__return: Ptr<Gen>, mut n: i32) {
    let __promise = Ptr::alloc(Gen_promise_type { v: n });
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        Gen_promise_type::get_return_object(LvalueRef::bind((__promise).clone()), __return.clone())
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &n;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_1: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_0: Ptr<std_suspend_always> = temporary!(
                            __tmp_1 = Rc::new(RefCell::new(
                                ({
                                    Gen_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_0).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_0 = __awaiter_0.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_2: Value<std_coroutine_handle_Gen_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                ({
                                                    std_coroutine_handle_Gen_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(( { std_coroutine_handle_Gen_promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_0).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(t, T::constructor_1(Ptr::<i8 >::from_string_literal(b"t" ) )); ;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while ( i < n ) { 'for_body: { { temporary!(__tmp_3: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_1: Ptr< std_suspend_always >  = temporary!(__tmp_3 = Rc::new(RefCell::new(( { Gen_promise_type::yield_value ( LvalueRef::bind((__promise ).clone()) , i , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_1 = __awaiter_1.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_4: Value<std_coroutine_handle_Gen_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_1 ).clone()) , ( { std_coroutine_handle_Gen_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(( { std_coroutine_handle_Gen_promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) } } ;
} i . postfix_inc () ;
} } } ( { Gen_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            Gen_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_5: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_2: Ptr<std_suspend_always> = temporary!(
                            __tmp_5 = Rc::new(RefCell::new(
                                ({
                                    Gen_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_2).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_2 = __awaiter_2.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_6: Value<std_coroutine_handle_Gen_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_2).clone()),
                                                ({
                                                    std_coroutine_handle_Gen_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(( { std_coroutine_handle_Gen_promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_2).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(x, (Gen), |x| ({ g_1(x.clone(), 3,) }));
        'loop_: while ({ Gen::next(LvalueRef::bind(x.as_pointer())) }) {
            printf!(
                b"%d ",
                ({
                    std_coroutine_handle_Gen_promise_type_::promise(LvalueRef::bind(field_ptr!(
                        x.as_pointer(),
                        h
                    )))
                })
                .as_pointer()
                .with(|__s| __s.v)
            );
        }
        printf!(b"\n");
    }
    {
        object!(x, (Gen), |x| ({ g_1(x.clone(), 3,) }));
        ({ Gen::next(LvalueRef::bind(x.as_pointer())) });
    }
    printf!(b"\n");
    0
}
pub fn exchange_0(
    object: LvalueRef<std_coroutine_handle_Gen_promise_type_>,
    value: RvalueRef<AnyPtr>,
) -> std_coroutine_handle_Gen_promise_type_ {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: std_coroutine_handle_Gen_promise_type_ = (*object.upgrade().deref()).clone();
    std_coroutine_handle_Gen_promise_type_::operator_assign_4(
        LvalueRef::bind((object).clone()),
        AnyPtr::default(),
    );
    return old;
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
