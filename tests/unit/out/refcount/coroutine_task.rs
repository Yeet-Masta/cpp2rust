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
pub struct std_coroutine_handle_Promise_void__ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Promise_void__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(promise: LvalueRef<Promise_void_>) -> std_coroutine_handle_Promise_void__ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_Promise_void__::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Promise_void__ {
        let mut result: std_coroutine_handle_Promise_void__ =
            <std_coroutine_handle_Promise_void__>::default();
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
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Promise_void_> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<Promise_void_>(),
        );
    }
}
impl Default for std_coroutine_handle_Promise_void__ {
    fn default() -> Self {
        {
            std_coroutine_handle_Promise_void__ {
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
pub struct std_coroutine_handle_Promise_int__ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Promise_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(promise: LvalueRef<Promise_int_>) -> std_coroutine_handle_Promise_int__ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_Promise_int__::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Promise_int__ {
        let mut result: std_coroutine_handle_Promise_int__ =
            <std_coroutine_handle_Promise_int__>::default();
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
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Promise_int_> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<Promise_int_>(),
        );
    }
}
impl Default for std_coroutine_handle_Promise_int__ {
    fn default() -> Self {
        {
            std_coroutine_handle_Promise_int__ {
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
pub struct std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn from_promise ( promise: LvalueRef<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { let promise = promise.as_pointer(); return ( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((((promise ).clone()) ).to_any() )) , ) } ) ;
} pub fn from_address ( mut address : AnyPtr , ) -> std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { let mut result : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ = <std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() ;
;
;
result . address_ = (address ).clone() ;
return result ;
} pub fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = this.const_cast(); return ( { std_coroutine_handle_void_::from_address ( this .with(|__s| __s . address_ .clone()) , ) } ) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . address_ .clone()) ).is_null() ) ;
} pub fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return libcc2rs::coroutine::done((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::destroy((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); return LvalueRef ::bind ( libcc2rs::coroutine::promise((this .with(|__s| __s . address_ .clone()) )) .reinterpret_cast::<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___>() ) ;
} }
impl Default for std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { address_ : AnyPtr::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Promise_long__ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Promise_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(promise: LvalueRef<Promise_long_>) -> std_coroutine_handle_Promise_long__ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_Promise_long__::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Promise_long__ {
        let mut result: std_coroutine_handle_Promise_long__ =
            <std_coroutine_handle_Promise_long__>::default();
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
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Promise_long_> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<Promise_long_>(),
        );
    }
}
impl Default for std_coroutine_handle_Promise_long__ {
    fn default() -> Self {
        {
            std_coroutine_handle_Promise_long__ {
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct Log {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl Log {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, s).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        printf!(b"+%s\n", (field_ref!(this, s).decay()));
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<Log>) {
        let o = o.as_pointer();
        field!(this, s).write(field!(o, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        {
            let __s = (Ptr::<i8>::from_string_literal(b"moved")).to_c_bytes();
            field!(o, s).with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Log>>) {
        let o = o.const_cast();
        field!(this, s).write({
            let mut r = (o.with(|__s| __s.s.clone()));
            r.pop();
            (Ptr::<i8>::from_string_literal(b"\'")).with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
}
impl Destructible for Log {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"-%s\n", (field_ref!(this, s).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Task_void__Awaiter {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Promise_void__,
}
impl Task_void__Awaiter {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_void__Awaiter {
    fn default() -> Self {
        {
            Task_void__Awaiter {
                h: <std_coroutine_handle_Promise_void__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Task_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Promise_void__,
}
impl Task_void_ {
    pub fn constructor_1(this: Ptr<Self>, mut h: std_coroutine_handle_Promise_void__) {
        field!(this, h).write((h).clone());
    }
    pub fn get(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_coroutine_handle_Promise_void__::resume(LvalueRef::bind(field_ptr!(this, h))) });
        ({
            Promise_void_::result(LvalueRef::bind(
                ({
                    std_coroutine_handle_Promise_void__::promise(LvalueRef::bind(field_ptr!(
                        this, h
                    )))
                })
                .as_pointer(),
            ))
        });
        return;
    }
}
impl Destructible for Task_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({ std_coroutine_handle_Promise_void__::to_bool(LvalueRef::bind(field_ptr!(this, h))) })
        {
            ({
                std_coroutine_handle_Promise_void__::destroy(LvalueRef::bind(field_ptr!(this, h)))
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Task_int__Awaiter {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Promise_int__,
}
impl Task_int__Awaiter {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return ({
            std_coroutine_handle_Promise_int__::done(LvalueRef::bind(field_ptr!(this, h)))
        });
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_pointer();
        field!(
            field!(
                ({
                    std_coroutine_handle_Promise_int__::promise(LvalueRef::bind(field_ptr!(
                        this, h
                    )))
                })
                .as_pointer(),
                __base
            ),
            continuation
        )
        .write((c).clone());
        return ({
            std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_(LvalueRef::bind(
                field_ptr!(this, h),
            ))
        });
    }
    pub fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            Promise_int_::result(LvalueRef::bind(
                ({
                    std_coroutine_handle_Promise_int__::promise(LvalueRef::bind(field_ptr!(
                        this, h
                    )))
                })
                .as_pointer(),
            ))
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_int__Awaiter {
    fn default() -> Self {
        {
            Task_int__Awaiter {
                h: <std_coroutine_handle_Promise_int__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Task_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Promise_int__,
}
impl Task_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut h: std_coroutine_handle_Promise_int__) {
        field!(this, h).write((h).clone());
    }
    pub fn operator_co_await(this: RvalueRef<Self>) -> Task_int__Awaiter {
        let this = this.as_pointer();
        return Task_int__Awaiter {
            h: this.with(|__s| __s.h.clone()),
        };
    }
}
impl Destructible for Task_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({ std_coroutine_handle_Promise_int__::to_bool(LvalueRef::bind(field_ptr!(this, h))) }) {
            ({ std_coroutine_handle_Promise_int__::destroy(LvalueRef::bind(field_ptr!(this, h))) });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Task_std_basic_string_char___Awaiter { #[offset(0)] #[byte_size(8)] pub h : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl Task_std_basic_string_char___Awaiter {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return ({
            std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::done ( LvalueRef::bind(field_ptr!(this , h) ) , )
        });
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_pointer();
        field!(field!((( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::promise ( LvalueRef::bind(field_ptr!(this , h) ) , ) } ) ).as_pointer(), __base), continuation) .write( (c ).clone() ) ;
        return ({
            std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_std_coroutine_handle_void_ ( LvalueRef::bind(field_ptr!(this , h) ) , )
        });
    }
    pub fn await_resume(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::result ( LvalueRef::bind((( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::promise ( LvalueRef::bind(field_ptr!(this , h) ) , ) } ) ).as_pointer() ) , __return.clone() , )
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_std_basic_string_char___Awaiter {
    fn default() -> Self {
        {
            Task_std_basic_string_char___Awaiter { h : <std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub h : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut h: std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____,
    ) {
        field!(this, h).write((h).clone());
    }
    pub fn operator_co_await(this: RvalueRef<Self>) -> Task_std_basic_string_char___Awaiter {
        let this = this.as_pointer();
        return Task_std_basic_string_char___Awaiter {
            h: this.with(|__s| __s.h.clone()),
        };
    }
}
impl Destructible for Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({
            std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_bool ( LvalueRef::bind(field_ptr!(this , h) ) , )
        }) {
            ({
                std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::destroy ( LvalueRef::bind(field_ptr!(this , h) ) , )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Task_long__Awaiter {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Promise_long__,
}
impl Task_long__Awaiter {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_long__Awaiter {
    fn default() -> Self {
        {
            Task_long__Awaiter {
                h: <std_coroutine_handle_Promise_long__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Task_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Promise_long__,
}
impl Task_long_ {
    pub fn constructor_1(this: Ptr<Self>, mut h: std_coroutine_handle_Promise_long__) {
        field!(this, h).write((h).clone());
    }
    pub fn get(this: LvalueRef<Self>) -> i64 {
        let this = this.as_pointer();
        ({ std_coroutine_handle_Promise_long__::resume(LvalueRef::bind(field_ptr!(this, h))) });
        return ({
            Promise_long_::result(LvalueRef::bind(
                ({
                    std_coroutine_handle_Promise_long__::promise(LvalueRef::bind(field_ptr!(
                        this, h
                    )))
                })
                .as_pointer(),
            ))
        });
    }
}
impl Destructible for Task_long_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({ std_coroutine_handle_Promise_long__::to_bool(LvalueRef::bind(field_ptr!(this, h))) })
        {
            ({
                std_coroutine_handle_Promise_long__::destroy(LvalueRef::bind(field_ptr!(this, h)))
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct PromiseBase_Final {}
impl PromiseBase_Final {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn await_suspend_2_struct_Promise_int_(
        this: LvalueRef<Self>,
        h: std_coroutine_handle_Promise_int__,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_Promise_int__> = Rc::new(RefCell::new(h));
        return {
            (*({ std_coroutine_handle_Promise_int__::promise(LvalueRef::bind(h.as_pointer())) })
                .as_pointer()
                .upgrade()
                .deref())
            .__base
            .continuation
            .clone()
        };
    }
    pub fn await_suspend_2_struct_Promise_class_std_basic_string_char___(
        this: LvalueRef<Self>,
        h : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let h : Value<std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ >  = Rc::new(RefCell::new(h)) ;
        return {
            (*(( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::promise ( LvalueRef::bind(h .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) . __base . continuation .clone()
        };
    }
    pub fn await_suspend_2_struct_Promise_void_(
        this: LvalueRef<Self>,
        h: std_coroutine_handle_Promise_void__,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_Promise_void__> = Rc::new(RefCell::new(h));
        return {
            (*({ std_coroutine_handle_Promise_void__::promise(LvalueRef::bind(h.as_pointer())) })
                .as_pointer()
                .upgrade()
                .deref())
            .__base
            .continuation
            .clone()
        };
    }
    pub fn await_suspend_2_struct_Promise_long_(
        this: LvalueRef<Self>,
        h: std_coroutine_handle_Promise_long__,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_Promise_long__> = Rc::new(RefCell::new(h));
        return {
            (*({ std_coroutine_handle_Promise_long__::promise(LvalueRef::bind(h.as_pointer())) })
                .as_pointer()
                .upgrade()
                .deref())
            .__base
            .continuation
            .clone()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct PromiseBase {
    #[offset(0)]
    #[byte_size(8)]
    pub continuation: std_coroutine_handle_void_,
    #[offset(8)]
    #[byte_size(8)]
    pub error: ExceptionPtr,
}
impl PromiseBase {
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> PromiseBase_Final {
        let this = this.as_pointer();
        return <PromiseBase_Final>::default();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let __rhs = libcc2rs::current_exception();
        field!(this, error).write(__rhs);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<PromiseBase>) {
        let _a0 = _a0.as_pointer();
        field!(this, continuation).write({ (*_a0.upgrade().deref()).continuation.clone() });
        field!(this, error).write(field!(_a0, error).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, continuation).write({ temporary!(__tmp_0: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(( { noop_coroutine_1 ( ) } ) )))) , ) } ) } );
        field!(this, error).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, error)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Promise_void_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: PromiseBase,
}
impl Upcast<PromiseBase> for Promise_void_ {
    fn upcast(__p: Ptr<Promise_void_>) -> Ptr<PromiseBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Promise_void_> for PromiseBase {
    fn downcast(__p: Ptr<PromiseBase>) -> Ptr<Promise_void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Promise_void_>(offset_of_field!(Promise_void_, __base))
        })
    }
}
impl Promise_void_ {
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn result(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((*this.upgrade().deref()).__base.error).is_null() {
            libcc2rs::rethrow_exception((this.with(|__s| __s.__base.error.clone())));
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        PromiseBase::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Promise_void_>) {
        let _a0 = _a0.as_pointer();
        PromiseBase::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: PromiseBase,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<PromiseBase> for Promise_int_ {
    fn upcast(__p: Ptr<Promise_int_>) -> Ptr<PromiseBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Promise_int_> for PromiseBase {
    fn downcast(__p: Ptr<PromiseBase>) -> Ptr<Promise_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Promise_int_>(offset_of_field!(Promise_int_, __base))
        })
    }
}
impl Promise_int_ {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<Task_int_>) {
        let this = this.as_pointer();
        Task_int_::constructor_1(
            __return.clone(),
            ({ std_coroutine_handle_Promise_int__::from_promise(LvalueRef::bind((this).clone())) }),
        );
        return;
    }
    pub fn result(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if !((*this.upgrade().deref()).__base.error).is_null() {
            libcc2rs::rethrow_exception((this.with(|__s| __s.__base.error.clone())));
        }
        return this.with(|__s| __s.value);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        PromiseBase::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, value).write(0_i32);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Promise_int_>) {
        let _a0 = _a0.as_pointer();
        PromiseBase::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
    pub fn return_value_2_int(this: LvalueRef<Self>, v: RvalueRef<i32>) {
        let this = this.as_pointer();
        let v = v.as_pointer();
        field!(this, value).write((v.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: PromiseBase,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<PromiseBase>
    for Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) -> Ptr<PromiseBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for PromiseBase
{
    fn downcast(
        __p: Ptr<PromiseBase>,
    ) -> Ptr<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr<Task_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let this = this.as_pointer();
        Task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(
            __return.clone(),
            ({
                std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_promise ( LvalueRef ::bind ( (this ).clone() ) , )
            }),
        );
        return;
    }
    pub fn result(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        if !((*this.upgrade().deref()).__base.error).is_null() {
            libcc2rs::rethrow_exception((this.with(|__s| __s.__base.error.clone())));
        }
        __return.write(field!(this, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        return;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        PromiseBase::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        PromiseBase::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn return_value_2_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        v: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let v = v.as_pointer();
        {
            field!(this, value).write(v.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Promise_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: PromiseBase,
    #[offset(16)]
    pub value: i64,
}
impl Upcast<PromiseBase> for Promise_long_ {
    fn upcast(__p: Ptr<Promise_long_>) -> Ptr<PromiseBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Promise_long_> for PromiseBase {
    fn downcast(__p: Ptr<PromiseBase>) -> Ptr<Promise_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Promise_long_>(offset_of_field!(Promise_long_, __base))
        })
    }
}
impl Promise_long_ {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<Task_long_>) {
        let this = this.as_pointer();
        Task_long_::constructor_1(
            __return.clone(),
            ({
                std_coroutine_handle_Promise_long__::from_promise(LvalueRef::bind((this).clone()))
            }),
        );
        return;
    }
    pub fn result(this: LvalueRef<Self>) -> i64 {
        let this = this.as_pointer();
        if !((*this.upgrade().deref()).__base.error).is_null() {
            libcc2rs::rethrow_exception((this.with(|__s| __s.__base.error.clone())));
        }
        return this.with(|__s| __s.value);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        PromiseBase::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, value).write(0_i64);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Promise_long_>) {
        let _a0 = _a0.as_pointer();
        PromiseBase::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
    pub fn return_value_2_long(this: LvalueRef<Self>, v: RvalueRef<i64>) {
        let this = this.as_pointer();
        let v = v.as_pointer();
        field!(this, value).write((v.read()));
    }
}
impl Promise_void_ {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<Task_void_>) {
        let this = this.as_pointer();
        Task_void_::constructor_1(
            __return.clone(),
            ({
                std_coroutine_handle_Promise_void__::from_promise(LvalueRef::bind((this).clone()))
            }),
        );
        return;
    }
}
pub fn add_2(__return: Ptr<Task_int_>, mut a: i32, mut b: i32) {
    let __promise = {
        let __p = Ptr::alloc(<Promise_int_ as ZeroInitialization>::zero_init());
        Promise_int_::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({ Promise_int_::get_return_object(LvalueRef::bind((__promise).clone()), __return.clone()) });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &a;
                let _ = &b;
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
                    temporary!(__tmp_1: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_0: Ptr<std_suspend_always> = temporary!(
                            __tmp_1 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::initial_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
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
                                        temporary!(__tmp_2: Value<std_coroutine_handle_Promise_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                ({
                                                    std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_int__::from_address ( __frame.clone() , ) } ) )))) , )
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
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_3 = Rc::new(RefCell::new(( a + b ) ))); Promise_int_::return_value_2_int ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , ) } ) } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            PromiseBase::unhandled_exception(LvalueRef::bind(field_ptr!(
                                __promise, __base
                            )))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_4: Value<PromiseBase_Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_1: Ptr<PromiseBase_Final> = temporary!(
                            __tmp_4 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::final_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                })
                            ))
                        );
                        if !({
                            PromiseBase_Final::await_ready(LvalueRef::bind((__awaiter_1).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_1 = __awaiter_1.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_5: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_5 = Rc::new(RefCell::new(
                                                        ({
                                                            PromiseBase_Final::await_suspend_2_struct_Promise_int_ ( LvalueRef::bind((__awaiter_1 ).clone()) , ( { std_coroutine_handle_Promise_int__::from_address ( __frame.clone() , ) } ) , )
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
                            PromiseBase_Final::await_resume(LvalueRef::bind((__awaiter_1).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn greet_3(
    __return: Ptr<Task_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    who: ParameterObject<Log>,
    how: LvalueRef<Const<Vec<i8>>>,
) {
    let who = who.as_pointer();
    let how = how.const_cast();
    let who = {
        let __p = Ptr::alloc(<Log as ZeroInitialization>::zero_init());
        Log::constructor_2(__p.clone(), RvalueRef::bind((who).clone()));
        __p
    };
    let __promise = {
        let __p = Ptr::alloc(<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
        Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(
            __p.clone(),
        );
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::get_return_object ( LvalueRef::bind((__promise ).clone()) , __return.clone() , )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned_who = ::libcc2rs::coroutine::OnDrop::new({
                    let who = who.clone();
                    move || {
                        {
                            let __p = who;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                let _ = &how;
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
                    temporary!(__tmp_6: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_2: Ptr<std_suspend_always> = temporary!(
                            __tmp_6 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::initial_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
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
                                        temporary!(__tmp_7: Value<std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_2).clone()),
                                                ({
                                                    std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( __frame.clone() , ) } ) )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_2).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(local, (Log ), |local| { temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Log::constructor_1(local.clone(), ParameterObject::bind(temporary!(__tmp_8 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"local" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) )  }); ;
;
let mut n : i32 = { temporary!(__tmp_10: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_3: Ptr< Task_int__Awaiter >  = temporary!(__tmp_9 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_10, ( { add_2 ( __tmp_10.as_pointer() , 1 , 2 , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_3 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_3 = __awaiter_3.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_12: Value<std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_3 ).clone()) , ( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_3 ).clone()) , ) } ) } } ;
;
;
{ temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_13 = Rc::new(RefCell::new({let mut __s = ({let mut __tmp2 = ({let mut __s = ({let mut r = ({ ((*how.upgrade().deref()) ).clone() }); r.pop(); (Ptr::<i8 >::from_string_literal(b" " ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} ); __s.append_chars(((*who.upgrade().deref()) . s ).chars()); __s} ); __tmp2.pop(); (Ptr::<i8 >::from_string_literal(b" " ) ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2} ); __s.append_chars(((*temporary!(__tmp_14 = Rc::new(RefCell::new((n ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) ).chars()); __s} ))); Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::return_value_2_class_std_basic_string_char_ ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            PromiseBase::unhandled_exception(LvalueRef::bind(field_ptr!(
                                __promise, __base
                            )))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_15: Value<PromiseBase_Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_4: Ptr<PromiseBase_Final> = temporary!(
                            __tmp_15 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::final_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                })
                            ))
                        );
                        if !({
                            PromiseBase_Final::await_ready(LvalueRef::bind((__awaiter_4).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_4 = __awaiter_4.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_16: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_16 = Rc::new(RefCell::new(
                                                        ({
                                                            PromiseBase_Final::await_suspend_2_struct_Promise_class_std_basic_string_char___ ( LvalueRef::bind((__awaiter_4 ).clone()) , ( { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( __frame.clone() , ) } ) , )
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
                            PromiseBase_Final::await_resume(LvalueRef::bind((__awaiter_4).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn fail_4(__return: Ptr<Task_int_>, i: i32) {
    let i: Value<i32> = Rc::new(RefCell::new(i));
    let __promise = {
        let __p = Ptr::alloc(<Promise_int_ as ZeroInitialization>::zero_init());
        Promise_int_::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({ Promise_int_::get_return_object(LvalueRef::bind((__promise).clone()), __return.clone()) });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &i;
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
                    temporary!(__tmp_17: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_5: Ptr<std_suspend_always> = temporary!(
                            __tmp_17 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::initial_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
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
                                        temporary!(__tmp_18: Value<std_coroutine_handle_Promise_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_5).clone()),
                                                ({
                                                    std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_int__::from_address ( __frame.clone() , ) } ) )))) , )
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
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { if ( (*i.borrow()) > 2 ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_runtime_error  as ZeroInitialization>::zero_init()); { temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_runtime_error::constructor_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new({let mut __s = (Ptr::<i8 >::from_string_literal(b"bad " ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_20 = Rc::new(RefCell::new(({ (*i.borrow())  }).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) )); __s} ))) )) } ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ]) ;
} ( { Promise_int_::return_value_2_int ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( i .as_pointer() ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            PromiseBase::unhandled_exception(LvalueRef::bind(field_ptr!(
                                __promise, __base
                            )))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_21: Value<PromiseBase_Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_6: Ptr<PromiseBase_Final> = temporary!(
                            __tmp_21 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::final_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                })
                            ))
                        );
                        if !({
                            PromiseBase_Final::await_ready(LvalueRef::bind((__awaiter_6).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_6 = __awaiter_6.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_22: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_22 = Rc::new(RefCell::new(
                                                        ({
                                                            PromiseBase_Final::await_suspend_2_struct_Promise_int_ ( LvalueRef::bind((__awaiter_6 ).clone()) , ( { std_coroutine_handle_Promise_int__::from_address ( __frame.clone() , ) } ) , )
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
                            PromiseBase_Final::await_resume(LvalueRef::bind((__awaiter_6).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn sum_5(__return: Ptr<Task_int_>) {
    let __promise = {
        let __p = Ptr::alloc(<Promise_int_ as ZeroInitialization>::zero_init());
        Promise_int_::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({ Promise_int_::get_return_object(LvalueRef::bind((__promise).clone()), __return.clone()) });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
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
                    temporary!(__tmp_23: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_7: Ptr<std_suspend_always> = temporary!(
                            __tmp_23 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::initial_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_7).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_7 = __awaiter_7.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_24: Value<std_coroutine_handle_Promise_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_7).clone()),
                                                ({
                                                    std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_int__::from_address ( __frame.clone() , ) } ) )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_7).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let total : Value<i32 > = Rc::new(RefCell::new(0 )) ;
;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while ( i < 5 ) { 'for_body: { match ::libcc2rs::coroutine::catch::<()>(&["St9exception", ], async {  { object!(l, (Log ), |l| { temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Log::constructor_1(l.clone(), ParameterObject::bind(temporary!(__tmp_25 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"try" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) )  }); ;
;
{ temporary!(__tmp_27: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_26: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_8: Ptr< Task_int__Awaiter >  = temporary!(__tmp_26 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_27, ( { fail_4 ( __tmp_27.as_pointer() , i , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_8 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_8 = __awaiter_8.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_29: Value<std_coroutine_handle_Promise_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_28: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_8 ).clone()) , ( { std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_int__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_8 ).clone()) , ) } ) } ;
(*total.borrow_mut()) += __rhs } ;
if ( i == 1 ) { return ::libcc2rs::Flow::Continue ;
} printf!( b"got %d\n" , (*total.borrow()) ) ;
; ::libcc2rs::Flow::Next } }).await { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Continue) => { break 'for_body ;
} Err(__caught) => { if let Some(__thrown) = __caught.get::<Ptr< std_exception > >("St9exception") { let e : Ptr< std_exception > = (__thrown ).clone() ;
printf!( b"caught %s\n" , ( { std_exception::what_virtual ( LvalueRef::bind((e ).clone()) , ) } ) ) ;
if ( i == 4 ) { break 'loop_ ;
} } else { unreachable!() } } _ => unreachable!(), } ;
} i . prefix_inc () ;
} } ( { Promise_int_::return_value_2_int ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( total .as_pointer() ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            PromiseBase::unhandled_exception(LvalueRef::bind(field_ptr!(
                                __promise, __base
                            )))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_30: Value<PromiseBase_Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_9: Ptr<PromiseBase_Final> = temporary!(
                            __tmp_30 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::final_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                })
                            ))
                        );
                        if !({
                            PromiseBase_Final::await_ready(LvalueRef::bind((__awaiter_9).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_9 = __awaiter_9.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_31: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_31 = Rc::new(RefCell::new(
                                                        ({
                                                            PromiseBase_Final::await_suspend_2_struct_Promise_int_ ( LvalueRef::bind((__awaiter_9 ).clone()) , ( { std_coroutine_handle_Promise_int__::from_address ( __frame.clone() , ) } ) , )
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
                            PromiseBase_Final::await_resume(LvalueRef::bind((__awaiter_9).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn all_6(__return: Ptr<Task_void_>) {
    let __promise = {
        let __p = Ptr::alloc(<Promise_void_ as ZeroInitialization>::zero_init());
        Promise_void_::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({ Promise_void_::get_return_object(LvalueRef::bind((__promise).clone()), __return.clone()) });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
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
                    temporary!(__tmp_32: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_10: Ptr<std_suspend_always> = temporary!(
                            __tmp_32 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::initial_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_10).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_10 = __awaiter_10.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_33: Value<std_coroutine_handle_Promise_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_10).clone()),
                                                ({
                                                    std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) )))) , )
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
                                (__awaiter_10).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(s, (Vec<i8> ), |s| { temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<Log > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_38: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_35: Value<Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_34: Value<Task_std_basic_string_char___Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_11: Ptr< Task_std_basic_string_char___Awaiter >  = temporary!(__tmp_34 = Rc::new(RefCell::new(( { Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_35, ( { temporary!(__tmp_36, Log::constructor_1(__tmp_36.as_pointer(), ParameterObject::bind(temporary!(__tmp_37 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"bob" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) ); temporary!(__tmp_38 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"hi" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); greet_3 ( __tmp_35.as_pointer() , ParameterObject::bind(__tmp_36.as_pointer()) , LvalueRef ::bind ( __tmp_38.as_pointer() ) , ) } ) )) , ) } ) ))) ;if !(( { Task_std_basic_string_char___Awaiter::await_ready ( LvalueRef::bind((__awaiter_11 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_11 = __awaiter_11.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_40: Value<std_coroutine_handle_Promise_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_39: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(( { Task_std_basic_string_char___Awaiter::await_suspend ( LvalueRef::bind((__awaiter_11 ).clone()) , ( { std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_std_basic_string_char___Awaiter::await_resume ( LvalueRef::bind((__awaiter_11 ).clone()) , s.clone() , ) } ) }  }); ;
;
printf!( b"%s\n" , (s .decay() ) ) ;
{ temporary!(__tmp_44: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_43: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_48: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_47: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_42: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_41: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%d\n" , { let __awaiter_12: Ptr< Task_int__Awaiter >  = temporary!(__tmp_41 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_42, ( { add_2 ( __tmp_42.as_pointer() , { let __awaiter_13: Ptr< Task_int__Awaiter >  = temporary!(__tmp_43 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_44, ( { add_2 ( __tmp_44.as_pointer() , 1 , 2 , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_13 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_13 = __awaiter_13.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_46: Value<std_coroutine_handle_Promise_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_45: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_13 ).clone()) , ( { std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_46 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_13 ).clone()) , ) } ) } , { let __awaiter_14: Ptr< Task_int__Awaiter >  = temporary!(__tmp_47 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_48, ( { add_2 ( __tmp_48.as_pointer() , 3 , 4 , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_14 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_14 = __awaiter_14.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_50: Value<std_coroutine_handle_Promise_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_49: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_14 ).clone()) , ( { std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_50 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_14 ).clone()) , ) } ) } , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_12 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_12 = __awaiter_12.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_52: Value<std_coroutine_handle_Promise_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_51: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_12 ).clone()) , ( { std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_12 ).clone()) , ) } ) } ) } ;
{ temporary!(__tmp_54: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_53: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"sum %d\n" , { let __awaiter_15: Ptr< Task_int__Awaiter >  = temporary!(__tmp_53 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_54, ( { sum_5 ( __tmp_54.as_pointer() , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_15 = __awaiter_15.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_56: Value<std_coroutine_handle_Promise_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_55: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_15 ).clone()) , ( { std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) } ) } ;
{ temporary!(__tmp_58: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_57: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_16: Ptr< Task_int__Awaiter >  = temporary!(__tmp_57 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_58, ( { fail_4 ( __tmp_58.as_pointer() , 7 , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_16 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_16 = __awaiter_16.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_60: Value<std_coroutine_handle_Promise_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_59: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_16 ).clone()) , ( { std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_16 ).clone()) , ) } ) } } ;
} ( { Promise_void_::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            PromiseBase::unhandled_exception(LvalueRef::bind(field_ptr!(
                                __promise, __base
                            )))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_61: Value<PromiseBase_Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_17: Ptr<PromiseBase_Final> = temporary!(
                            __tmp_61 = Rc::new(RefCell::new(
                                ({
                                    PromiseBase::final_suspend(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                })
                            ))
                        );
                        if !({
                            PromiseBase_Final::await_ready(LvalueRef::bind((__awaiter_17).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_17 = __awaiter_17.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_62: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_62 = Rc::new(RefCell::new(
                                                        ({
                                                            PromiseBase_Final::await_suspend_2_struct_Promise_void_ ( LvalueRef::bind((__awaiter_17 ).clone()) , ( { std_coroutine_handle_Promise_void__::from_address ( __frame.clone() , ) } ) , )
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
                            PromiseBase_Final::await_resume(LvalueRef::bind((__awaiter_17).clone()))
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
    match ::libcc2rs::catch::<()>(&["St13runtime_error"], || {
        {
            temporary!(__tmp_63: Value<Task_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                Task_void_::get(LvalueRef::bind(temporary!(
                    __tmp_63,
                    ({ all_6(__tmp_63.as_pointer(),) })
                )))
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_runtime_error>>("St13runtime_error") {
                let e: Ptr<std_runtime_error> = (__thrown).clone();
                printf!(
                    b"main %s\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        object!(
            t,
            (Task_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |t| {
                temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_64: Value<Log > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_66: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_64,
                        Log::constructor_1(
                            __tmp_64.as_pointer(),
                            ParameterObject::bind(temporary!(
                                __tmp_65 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"unused")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            ))
                        )
                    );
                    temporary!(
                        __tmp_66 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    greet_3(
                        t.clone(),
                        ParameterObject::bind(__tmp_64.as_pointer()),
                        LvalueRef::bind(__tmp_66.as_pointer()),
                    )
                })
            }
        );
    }
    let mut n: i64 = 0_i64;
    let many: Value<FnPtr<fn(Ptr<Task_long_>, i64)>> = Rc::new(RefCell::new(FnPtr::<
        fn(Ptr<Task_long_>, i64),
    >::new(
        |__return: Ptr<Task_long_>, mut count: i64| {
            let __promise = {
                let __p = Ptr::alloc(<Promise_long_ as ZeroInitialization>::zero_init());
                Promise_long_::constructor_1(__p.clone());
                __p
            };
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
            ({
                Promise_long_::get_return_object(
                    LvalueRef::bind((__promise).clone()),
                    __return.clone(),
                )
            });
            ::libcc2rs::coroutine::start(&__frame, {
                let __frame = __frame.clone();
                async move {
                    {
                        let _ = &count;
                        let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                            let __promise = __promise.clone();
                            move || {
                                {
                                    let __p = __promise;
                                    if !__p.is_null() {
                                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                                            __p.clone(),
                                        ));
                                        __p.delete();
                                    }
                                };
                            }
                        });
                        {
                            temporary!(__tmp_67: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_18: Ptr<std_suspend_always> = temporary!(
                                    __tmp_67 = Rc::new(RefCell::new(
                                        ({
                                            PromiseBase::initial_suspend(LvalueRef::bind(
                                                field_ptr!(__promise, __base),
                                            ))
                                        })
                                    ))
                                );
                                if !({
                                    std_suspend_always::await_ready(LvalueRef::bind(
                                        (__awaiter_18).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_18 = __awaiter_18.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            {
                                                temporary!(__tmp_68: Value<std_coroutine_handle_Promise_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                ({
                                                    std_suspend_always::await_suspend(
                                                        LvalueRef::bind((__awaiter_18).clone()),
                                                        ({
                                                            std_coroutine_handle_Promise_long__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_68 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_long__::from_address ( __frame.clone() , ) } ) )))) , )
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
                                        (__awaiter_18).clone(),
                                    ))
                                })
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let r : Value<i64 > = Rc::new(RefCell::new(0_i64 )) ;
;
;
{ let mut i : i64 = 0_i64 ;
;
;
'loop_: while ( i < count ) { 'for_body: { { temporary!(__tmp_70: Value<Task_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_69: Value<Task_int__Awaiter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = ( { let __awaiter_19: Ptr< Task_int__Awaiter >  = temporary!(__tmp_69 = Rc::new(RefCell::new(( { Task_int_ :: operator_co_await ( RvalueRef::bind(temporary!(__tmp_70, ( { add_2 ( __tmp_70.as_pointer() , ( i as i32 ) , 1 , ) } ) )) , ) } ) ))) ;if !(( { Task_int__Awaiter::await_ready ( LvalueRef::bind((__awaiter_19 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_19 = __awaiter_19.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_72: Value<std_coroutine_handle_Promise_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_71: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_71 = Rc::new(RefCell::new(( { Task_int__Awaiter::await_suspend ( LvalueRef::bind((__awaiter_19 ).clone()) , ( { std_coroutine_handle_Promise_long__::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(( { std_coroutine_handle_Promise_long__::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Task_int__Awaiter::await_resume ( LvalueRef::bind((__awaiter_19 ).clone()) , ) } ) } as i64 ) ;
(*r.borrow_mut()) += __rhs } ;
} i . prefix_inc () ;
} } ( { Promise_long_::return_value_2_long ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( r .as_pointer() ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                                ({
                                    PromiseBase::unhandled_exception(LvalueRef::bind(field_ptr!(
                                        __promise, __base
                                    )))
                                });
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_73: Value<PromiseBase_Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_20: Ptr<PromiseBase_Final> = temporary!(
                                    __tmp_73 = Rc::new(RefCell::new(
                                        ({
                                            PromiseBase::final_suspend(LvalueRef::bind(field_ptr!(
                                                __promise, __base
                                            )))
                                        })
                                    ))
                                );
                                if !({
                                    PromiseBase_Final::await_ready(LvalueRef::bind(
                                        (__awaiter_20).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_20 = __awaiter_20.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            ::libcc2rs::coroutine::Resumption::Transfer({
                                                temporary!(__tmp_74: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                ({
                                                    std_coroutine_handle_void_::address(
                                                        LvalueRef::bind(temporary!(
                                                            __tmp_74 = Rc::new(RefCell::new(
                                                                ({
                                                                    PromiseBase_Final::await_suspend_2_struct_Promise_long_ ( LvalueRef::bind((__awaiter_20 ).clone()) , ( { std_coroutine_handle_Promise_long__::from_address ( __frame.clone() , ) } ) , )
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
                                    PromiseBase_Final::await_resume(LvalueRef::bind(
                                        (__awaiter_20).clone(),
                                    ))
                                })
                            }
                        };
                    }
                }
            });
        },
    )));
    {
        temporary!(__tmp_75: Value<Task_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld\n",
            ({
                Task_long_::get(LvalueRef::bind(temporary!(
                    __tmp_75,
                    ({ (*many.borrow()).call(__tmp_75.as_pointer(), 20000_i64,) })
                )))
            })
        )
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_noop_promise_0.with(|_| ());
}
