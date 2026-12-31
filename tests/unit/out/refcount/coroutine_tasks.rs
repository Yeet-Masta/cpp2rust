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
pub struct std_coroutine_handle_std_noop_coroutine_promise_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_noop_coroutine_promise_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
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
        return true;
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_noop_coroutine_promise> {
        let this = this.const_cast();
        return LvalueRef::bind(__cpp2rust_noop_promise_0.with(|v| v.as_pointer()));
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return this.with(|__s| __s.address_.clone());
    }
}
impl Default for std_coroutine_handle_std_noop_coroutine_promise_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_noop_coroutine_promise_ {
                address_: <AnyPtr as libcc2rs::coroutine::Handle>::noop(),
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
pub struct std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_
{
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn from_promise ( promise: LvalueRef<Gen_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let promise = promise.as_pointer(); return ( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((((promise ).clone()) ).to_any() )) , ) } ) ;
} pub fn from_address ( mut address : AnyPtr , ) -> std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let mut result : std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = <std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() ;
;
;
result . address_ = (address ).clone() ;
return result ;
} pub fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = this.const_cast(); return ( { std_coroutine_handle_void_::from_address ( this .with(|__s| __s . address_ .clone()) , ) } ) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . address_ .clone()) ).is_null() ) ;
} pub fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return libcc2rs::coroutine::done((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn resume ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::resume((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::destroy((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Gen_std_basic_string_char___promise_type > { let this = this.const_cast(); return LvalueRef ::bind ( libcc2rs::coroutine::promise((this .with(|__s| __s . address_ .clone()) )) .reinterpret_cast::<Gen_std_basic_string_char___promise_type>() ) ;
} }
impl Default for std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { fn default() -> Self { { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { address_ : AnyPtr::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Task_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Task_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<Task_promise_type>,
    ) -> std_coroutine_handle_Task_promise_type_ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_Task_promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Task_promise_type_ {
        let mut result: std_coroutine_handle_Task_promise_type_ =
            <std_coroutine_handle_Task_promise_type_>::default();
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
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Task_promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<Task_promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_Task_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Task_promise_type_ {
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
pub struct std_noop_coroutine_promise {}
libcc2rs::shared_static!(
    pub static __cpp2rust_noop_promise_0: Value<std_noop_coroutine_promise> =
        Rc::new(RefCell::new(<std_noop_coroutine_promise>::default()));
);
pub fn noop_coroutine_1() -> std_coroutine_handle_std_noop_coroutine_promise_ {
    return <std_coroutine_handle_std_noop_coroutine_promise_>::default();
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Gen_std_basic_string_char___promise_type {
    #[offset(0)]
    #[byte_size(32)]
    pub v: Vec<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pub e: ExceptionPtr,
}
impl Gen_std_basic_string_char___promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr<Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let this = this.as_pointer();
        Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(
            __return.clone(),
            ({
                std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , )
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
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let __rhs = libcc2rs::current_exception();
        field!(this, e).write(__rhs);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Gen_std_basic_string_char___promise_type>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write(field!(_a0, v).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
        field!(this, e).write(field!(_a0, e).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
        field!(this, e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
    pub fn yield_value_4_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        u: RvalueRef<Vec<i8>>,
    ) -> std_suspend_always {
        let this = this.as_pointer();
        let u = u.as_pointer();
        {
            field!(this, v).write(u.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
        return <std_suspend_always>::default();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub h : std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut h: std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_,
    ) {
        field!(this, h).write((h).clone());
    }
    pub fn next(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        ({
            std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(field_ptr!(this , h) ) , )
        });
        if !((*(( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(field_ptr!(this , h) ) , ) } ) ).as_pointer().upgrade().deref()) . e ).is_null() { libcc2rs::rethrow_exception(((( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(field_ptr!(this , h) ) , ) } ) ).as_pointer().with(|__s| __s . e .clone()) )) ;
}
        return !({
            std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::done ( LvalueRef::bind(field_ptr!(this , h) ) , )
        });
    }
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( field_ref!((( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(field_ptr!(this , h) ) , ) } ) ).as_pointer() , v).as_pointer() ) ;
    }
}
impl Destructible for Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({
            std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_bool ( LvalueRef::bind(field_ptr!(this , h) ) , )
        }) {
            ({
                std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::destroy ( LvalueRef::bind(field_ptr!(this , h) ) , )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Tr {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl Tr {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
    }
}
impl Destructible for Tr {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%s ", (field_ref!(this, n).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
pub fn words_2(
    __return: Ptr<Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    v: ParameterObject<CxxVector<Vec<i8>>>,
    p: ParameterObject<Tr>,
) {
    let v = v.as_pointer();
    let p = p.as_pointer();
    let v = {
        let __p = Ptr::alloc(<CxxVector<Vec<i8>> as ZeroInitialization>::zero_init());
        CxxVector::construct((__p.clone()), (((v).clone()).bind_rvalue(),));
        __p
    };
    let p = Ptr::alloc((*p.upgrade().deref()).clone());
    let __promise = {
        let __p = Ptr::alloc(
            <Gen_std_basic_string_char___promise_type as ZeroInitialization>::zero_init(),
        );
        Gen_std_basic_string_char___promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        Gen_std_basic_string_char___promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned_p = ::libcc2rs::coroutine::OnDrop::new({
                    let p = p.clone();
                    move || {
                        {
                            let __p = p;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                let _owned_v = ::libcc2rs::coroutine::OnDrop::new({
                    let v = v.clone();
                    move || {
                        {
                            let __p = v;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_0: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_0: Ptr<std_suspend_always> = temporary!(
                            __tmp_0 = Rc::new(RefCell::new(
                                ({
                                    Gen_std_basic_string_char___promise_type::initial_suspend(
                                        LvalueRef::bind((__promise).clone()),
                                    )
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
                                        temporary!(__tmp_1: Value<std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                ({
                                                    std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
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
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let l : Value<Tr > = Rc::new(RefCell::new(Tr { n : {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"local" ) ).to_c_bytes(); __bytes.push(0); __bytes} , } )) ;
;
let _dtor_l = DestroyGuard::new(&l) ;
;
{ ;
let __begin1 : Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )) ;
;
;
let __end1 : Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) ;
;
;
'loop_: for _ in Iterator::new( (__begin1 .as_pointer() ).bind_lvalue() , (__end1 .as_pointer() ).bind_lvalue_const() ) { let s : Ptr< Vec<i8> > = (Indirection::indirection((__begin1 .as_pointer() ).bind_lvalue_const())).as_pointer() ;
;
;
let in_ : Value<Tr > = Rc::new(RefCell::new(Tr { n : (((*s.upgrade().deref()) ) ).clone() , } )) ;
;
let _dtor_in_ = DestroyGuard::new(&in_) ;
;
{ temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_1: Ptr< std_suspend_always >  = temporary!(__tmp_2 = Rc::new(RefCell::new(( { temporary!(__tmp_3 = Rc::new(RefCell::new({let mut r = ({ ((*s.upgrade().deref()) ).clone() }); r.pop(); (Ptr::<i8 >::from_string_literal(b"!" ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} ))); Gen_std_basic_string_char___promise_type::yield_value_4_class_std_basic_string_char_ ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_1 = __awaiter_1.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_4: Value<std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_1 ).clone()) , ( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) } } ;
} } ::libcc2rs::throw(Ptr::alloc( 5 ) , "int", [("i", |__p| Box::new(__p)), ]) ;
} ( { Gen_std_basic_string_char___promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            Gen_std_basic_string_char___promise_type::unhandled_exception(
                                LvalueRef::bind((__promise).clone()),
                            )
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
                                    Gen_std_basic_string_char___promise_type::final_suspend(
                                        LvalueRef::bind((__promise).clone()),
                                    )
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
                                        temporary!(__tmp_6: Value<std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_2).clone()),
                                                ({
                                                    std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(( { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Task_promise_type_Fin {}
impl Task_promise_type_Fin {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        h: std_coroutine_handle_Task_promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_Task_promise_type_> = Rc::new(RefCell::new(h));
        return {
            temporary!(__tmp_7: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if ({
                std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(
                    ({
                        std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(
                            h.as_pointer(),
                        ))
                    })
                    .as_pointer(),
                    cont
                )))
            }) {
                ({
                    std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(
                        h.as_pointer(),
                    ))
                })
                .as_pointer()
                .with(|__s| __s.cont.clone())
            } else {
                ({
                    std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                        LvalueRef::bind(temporary!(
                            __tmp_7 = Rc::new(RefCell::new(({ noop_coroutine_1() })))
                        )),
                    )
                })
            }
        };
    }
    pub fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Task_promise_type {
    #[offset(0)]
    pub r: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub cont: std_coroutine_handle_void_,
}
impl Task_promise_type {
    pub fn get_return_object(this: LvalueRef<Self>) -> Task {
        let this = this.as_pointer();
        return Task {
            h: ({
                std_coroutine_handle_Task_promise_type_::from_promise(LvalueRef::bind(
                    (this).clone(),
                ))
            }),
        };
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> Task_promise_type_Fin {
        let this = this.as_pointer();
        return <Task_promise_type_Fin>::default();
    }
    pub fn return_value(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        field!(this, r).write(x);
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::terminate();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_promise_type {
    fn default() -> Self {
        {
            Task_promise_type {
                r: 0,
                cont: <std_coroutine_handle_void_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Task {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Task_promise_type_,
}
impl Task {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_pointer();
        field!(
            ({
                std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    this, h
                )))
            })
            .as_pointer(),
            cont
        )
        .write((c).clone());
        return ({
            std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_(LvalueRef::bind(
                field_ptr!(this, h),
            ))
        });
    }
    pub fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut r: i32 = ({
            std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(field_ptr!(this, h)))
        })
        .as_pointer()
        .with(|__s| __s.r);
        ({
            std_coroutine_handle_Task_promise_type_::destroy(LvalueRef::bind(field_ptr!(this, h)))
        });
        return r;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task {
    fn default() -> Self {
        {
            Task {
                h: <std_coroutine_handle_Task_promise_type_>::default(),
            }
        }
    }
}
pub fn leaf_3(mut x: i32) -> Task {
    let __promise = Ptr::alloc(Task_promise_type {
        r: x,
        cont: <std_coroutine_handle_void_>::default(),
    });
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = ({ Task_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &x;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_8: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_3: Ptr<std_suspend_always> = temporary!(
                            __tmp_8 = Rc::new(RefCell::new(
                                ({
                                    Task_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_3).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_3 = __awaiter_3.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_9: Value<std_coroutine_handle_Task_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_3).clone()),
                                                ({
                                                    std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( { std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_3).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    {
                        {
                            ({
                                Task_promise_type::return_value(
                                    LvalueRef::bind((__promise).clone()),
                                    (x * 2),
                                )
                            });
                            return ::libcc2rs::Flow::Return(());
                        };
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            Task_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_10: Value<Task_promise_type_Fin > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_4: Ptr<Task_promise_type_Fin> = temporary!(
                            __tmp_10 = Rc::new(RefCell::new(
                                ({
                                    Task_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                })
                            ))
                        );
                        if !({
                            Task_promise_type_Fin::await_ready(LvalueRef::bind(
                                (__awaiter_4).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_4 = __awaiter_4.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_11: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_11 = Rc::new(RefCell::new(
                                                        ({
                                                            Task_promise_type_Fin::await_suspend(
                                                                LvalueRef::bind(
                                                                    (__awaiter_4).clone(),
                                                                ),
                                                                ({
                                                                    std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , )
                                                                }),
                                                            )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            Task_promise_type_Fin::await_resume(LvalueRef::bind(
                                (__awaiter_4).clone(),
                            ))
                        })
                    }
                };
            }
        }
    });
    __object
}
pub fn mid_4(mut n: i32) -> Task {
    let __promise = Ptr::alloc(Task_promise_type {
        r: n,
        cont: <std_coroutine_handle_void_>::default(),
    });
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = ({ Task_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) });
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
                    temporary!(__tmp_12: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_5: Ptr<std_suspend_always> = temporary!(
                            __tmp_12 = Rc::new(RefCell::new(
                                ({
                                    Task_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_5).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_5 = __awaiter_5.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_13: Value<std_coroutine_handle_Task_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_5).clone()),
                                                ({
                                                    std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(( { std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_5).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let s : Value<i32 > = Rc::new(RefCell::new(0 )) ;
;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while ( i < n ) { 'for_body: { { temporary!(__tmp_14: Value<Task > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_6: Ptr< Task >  = temporary!(__tmp_14 = Rc::new(RefCell::new(( { leaf_3 ( i , ) } ) ))) ;if !(( { Task::await_ready ( LvalueRef::bind((__awaiter_6 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_6 = __awaiter_6.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_16: Value<std_coroutine_handle_Task_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( { Task::await_suspend ( LvalueRef::bind((__awaiter_6 ).clone()) , ( { std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(( { std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task::await_resume ( LvalueRef::bind((__awaiter_6 ).clone()) , ) } ) } ;
(*s.borrow_mut()) += __rhs } ;
} i . prefix_inc () ;
} } ( { Task_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) , { (*s.borrow())  } , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            Task_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_17: Value<Task_promise_type_Fin > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_7: Ptr<Task_promise_type_Fin> = temporary!(
                            __tmp_17 = Rc::new(RefCell::new(
                                ({
                                    Task_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                })
                            ))
                        );
                        if !({
                            Task_promise_type_Fin::await_ready(LvalueRef::bind(
                                (__awaiter_7).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_7 = __awaiter_7.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_18: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_18 = Rc::new(RefCell::new(
                                                        ({
                                                            Task_promise_type_Fin::await_suspend(
                                                                LvalueRef::bind(
                                                                    (__awaiter_7).clone(),
                                                                ),
                                                                ({
                                                                    std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , )
                                                                }),
                                                            )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            Task_promise_type_Fin::await_resume(LvalueRef::bind(
                                (__awaiter_7).clone(),
                            ))
                        })
                    }
                };
            }
        }
    });
    __object
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Obj {
    #[offset(0)]
    pub k: i32,
}
impl Obj {
    pub fn m(this: LvalueRef<Self>, mut a: i32) -> Task {
        let this = this.as_pointer();
        let __promise = Ptr::alloc(<Task_promise_type>::default());
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
        let __object =
            ({ Task_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) });
        ::libcc2rs::coroutine::start(&__frame, {
            let __frame = __frame.clone();
            async move {
                {
                    let _ = &a;
                    let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                        let __promise = __promise.clone();
                        move || {
                            __promise.delete();
                        }
                    });
                    {
                        temporary!(__tmp_19: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_8: Ptr<std_suspend_always> = temporary!(
                                __tmp_19 = Rc::new(RefCell::new(
                                    ({
                                        Task_promise_type::initial_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    })
                                ))
                            );
                            if !({
                                std_suspend_always::await_ready(LvalueRef::bind(
                                    (__awaiter_8).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_8 = __awaiter_8.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_20: Value<std_coroutine_handle_Task_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            ({
                                                std_suspend_always::await_suspend(
                                                    LvalueRef::bind((__awaiter_8).clone()),
                                                    ({
                                                        std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(( { std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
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
                                std_suspend_always::await_resume(LvalueRef::bind(
                                    (__awaiter_8).clone(),
                                ))
                            })
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let lam : Value<FnPtr<fn(i32 ,) -> Task > > = Rc::new(RefCell::new(lambda! ( { let this_ : Value<Ptr< Obj > > = Rc::new(RefCell::new((this ).clone())) ;
} , | mut b : i32 , | -> Task { let __promise = Ptr::alloc( Task_promise_type { r : b , cont : <std_coroutine_handle_void_ >::default() , } ) ; let __frame = ::libcc2rs::coroutine::Handle::create((( __promise ) ).to_any() ); let __object = ( { Task_promise_type::get_return_object ( LvalueRef::bind((__promise ).clone()) , ) } ) ; ::libcc2rs::coroutine::start(&__frame, { let __frame = __frame.clone(); async move {  { let _ = &b;let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({ let __promise = __promise.clone(); move ||  { __promise .delete() ; } }); { temporary!(__tmp_21: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_9: Ptr< std_suspend_always >  = temporary!(__tmp_21 = Rc::new(RefCell::new(( { Task_promise_type::initial_suspend ( LvalueRef::bind((__promise ).clone()) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_9 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_9 = __awaiter_9.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_22: Value<std_coroutine_handle_Task_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_9 ).clone()) , ( { std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(( { std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_9 ).clone()) , ) } ) } } ;
;
let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { ( { Task_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) , { ( b + (*this_.borrow()) .with(|__s| __s . k ) )  } , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await; if let Err(__caught) = __result { ::libcc2rs::coroutine::unhandled(&__frame, __caught, ||  { ( { Task_promise_type::unhandled_exception ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
; }).await; } { temporary!(__tmp_23: Value<Task_promise_type_Fin > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_10: Ptr< Task_promise_type_Fin >  = temporary!(__tmp_23 = Rc::new(RefCell::new(( { Task_promise_type::final_suspend ( LvalueRef::bind((__promise ).clone()) , ) } ) ))) ;if !(( { Task_promise_type_Fin::await_ready ( LvalueRef::bind((__awaiter_10 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_10 = __awaiter_10.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_24: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(( { Task_promise_type_Fin::await_suspend ( LvalueRef::bind((__awaiter_10 ).clone()) , ( { std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await; } ( { Task_promise_type_Fin::await_resume ( LvalueRef::bind((__awaiter_10 ).clone()) , ) } ) } } ;
;
 } } }); __object } ) )) ;
;
;
{ temporary!(__tmp_25: Value<Task > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { Task_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) , ( { let __awaiter_11: Ptr< Task >  = temporary!(__tmp_25 = Rc::new(RefCell::new(( { (*lam.borrow()) .call ( a , ) } ) ))) ;if !(( { Task::await_ready ( LvalueRef::bind((__awaiter_11 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_11 = __awaiter_11.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_27: Value<std_coroutine_handle_Task_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_26: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(( { Task::await_suspend ( LvalueRef::bind((__awaiter_11 ).clone()) , ( { std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(( { std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task::await_resume ( LvalueRef::bind((__awaiter_11 ).clone()) , ) } ) } + this .with(|__s| __s . k ) ) , ) } ) } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                            ({
                                Task_promise_type::unhandled_exception(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            });
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_28: Value<Task_promise_type_Fin > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_12: Ptr<Task_promise_type_Fin> = temporary!(
                                __tmp_28 = Rc::new(RefCell::new(
                                    ({
                                        Task_promise_type::final_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    })
                                ))
                            );
                            if !({
                                Task_promise_type_Fin::await_ready(LvalueRef::bind(
                                    (__awaiter_12).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_12 = __awaiter_12.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        ::libcc2rs::coroutine::Resumption::Transfer({
                                            temporary!(__tmp_29: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            ({
                                                std_coroutine_handle_void_::address(
                                                    LvalueRef::bind(temporary!(
                                                        __tmp_29 = Rc::new(RefCell::new(
                                                            ({
                                                                Task_promise_type_Fin::await_suspend(
                                                                    LvalueRef::bind(
                                                                        (__awaiter_12).clone(),
                                                                    ),
                                                                    ({
                                                                        std_coroutine_handle_Task_promise_type_::from_address ( __frame.clone() , )
                                                                    }),
                                                                )
                                                            })
                                                        ))
                                                    )),
                                                )
                                            })
                                        })
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            ({
                                Task_promise_type_Fin::await_resume(LvalueRef::bind(
                                    (__awaiter_12).clone(),
                                ))
                            })
                        }
                    };
                }
            }
        });
        __object
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Obj {
    fn default() -> Self {
        { Obj { k: 7 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(
            g,
            (Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |g| {
                temporary!(__tmp_31: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_30: Value<CxxVector<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_32: Value<Tr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_30,
                        CxxVector::construct(
                            (__tmp_30.as_pointer()),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                (temporary!(
                                    __tmp_31 = Rc::new(RefCell::new(Box::<[_]>::from([
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                    ])))
                                )
                                .decay()),
                                2
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),)
                        )
                    );
                    temporary!(
                        __tmp_32 = Rc::new(RefCell::new(Tr {
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"param")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        }))
                    );
                    words_2(
                        g.clone(),
                        ParameterObject::bind(__tmp_30.as_pointer()),
                        ParameterObject::bind(__tmp_32.as_pointer()),
                    )
                })
            }
        );
        match ::libcc2rs::catch::<()>(&["i"], || {
            'loop_: while ({
                Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::next(
                    LvalueRef::bind(g.as_pointer()),
                )
            }) {
                printf!( b"%s " , ((( { Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(g .as_pointer() ) , ) } ) ).as_pointer() .decay()) );
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                    let mut i: i32 = (__thrown.read());
                    printf!(b"| %d\n", i);
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    {
        object!(
            g,
            (Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |g| {
                temporary!(__tmp_34: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_33: Value<CxxVector<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_35: Value<Tr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_33,
                        CxxVector::construct(
                            (__tmp_33.as_pointer()),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                (temporary!(
                                    __tmp_34 = Rc::new(RefCell::new(Box::<[_]>::from([
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                    ])))
                                )
                                .decay()),
                                2
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),)
                        )
                    );
                    temporary!(
                        __tmp_35 = Rc::new(RefCell::new(Tr {
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        }))
                    );
                    words_2(
                        g.clone(),
                        ParameterObject::bind(__tmp_33.as_pointer()),
                        ParameterObject::bind(__tmp_35.as_pointer()),
                    )
                })
            }
        );
        ({
            Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::next(
                LvalueRef::bind(g.as_pointer()),
            )
        });
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let t: Value<Task> = Rc::new(RefCell::new(({ mid_4(5) })));
    ({
        std_coroutine_handle_Task_promise_type_::resume(LvalueRef::bind(field_ptr!(
            t.as_pointer(),
            h
        )))
    });
    printf!(
        b"%d\n",
        ({
            std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        })
        .as_pointer()
        .with(|__s| __s.r)
    );
    ({
        std_coroutine_handle_Task_promise_type_::destroy(LvalueRef::bind(field_ptr!(
            t.as_pointer(),
            h
        )))
    });
    let o: Value<Obj> = Rc::new(RefCell::new(<Obj>::default()));
    let u: Value<Task> = Rc::new(RefCell::new(
        ({ Obj::m(LvalueRef::bind(o.as_pointer()), 1) }),
    ));
    ({
        std_coroutine_handle_Task_promise_type_::resume(LvalueRef::bind(field_ptr!(
            u.as_pointer(),
            h
        )))
    });
    printf!(
        b"%d\n",
        ({
            std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(field_ptr!(
                u.as_pointer(),
                h
            )))
        })
        .as_pointer()
        .with(|__s| __s.r)
    );
    ({
        std_coroutine_handle_Task_promise_type_::destroy(LvalueRef::bind(field_ptr!(
            u.as_pointer(),
            h
        )))
    });
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_noop_promise_0.with(|_| ());
}
