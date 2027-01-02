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
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<i32 >, rest: Ptr< i8 > , ) { let first = first.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(field_ptr!(this, __base), tag , (rest ).clone() ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(this, element).write( first.read()  ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(32)] pub element : i32 , }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(this, element).write({ (*_a0.upgrade().deref()) . element  } ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: Ptr< i8 > , ) { field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); field!(this, element).write({let mut __bytes = (first ).to_c_bytes(); __bytes.push(0); __bytes} ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: Ptr<i8>) {
        let values_0 = values_0.as_pointer();
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), (values_1 ).clone() ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __elements)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__std_basic_string_char___unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(40)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __elements)));
            }
        });
    }
}
pub fn get_3(
    t: RvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_4(
    t: RvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> RvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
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
        return field!(this, address_).cloned();
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, address_).cloned()).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done(field!(this, address_).cloned());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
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
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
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
        return LvalueRef::bind(__cpp2rust_noop_promise_5.with(|v| v.as_pointer()));
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return field!(this, address_).cloned();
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
pub struct std_coroutine_handle_Job_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Job_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Job_promise_type_ {
        let mut result: std_coroutine_handle_Job_promise_type_ =
            <std_coroutine_handle_Job_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
}
impl Default for std_coroutine_handle_Job_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Job_promise_type_ {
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
pub struct std_coroutine_handle_ChanTask_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_ChanTask_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<ChanTask_promise_type>,
    ) -> std_coroutine_handle_ChanTask_promise_type_ {
        let promise = promise.as_pointer();
        return {
            std_coroutine_handle_ChanTask_promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((promise).clone()).to_any()),
            )
        };
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_ChanTask_promise_type_ {
        let mut result: std_coroutine_handle_ChanTask_promise_type_ =
            <std_coroutine_handle_ChanTask_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done(field!(this, address_).cloned());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<ChanTask_promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise(field!(this, address_).cloned())
                .reinterpret_cast::<ChanTask_promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_ChanTask_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_ChanTask_promise_type_ {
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
pub struct std_coroutine_handle_SymTask_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_SymTask_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<SymTask_promise_type>,
    ) -> std_coroutine_handle_SymTask_promise_type_ {
        let promise = promise.as_pointer();
        return {
            std_coroutine_handle_SymTask_promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((promise).clone()).to_any()),
            )
        };
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return field!(this, address_).cloned();
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_SymTask_promise_type_ {
        let mut result: std_coroutine_handle_SymTask_promise_type_ =
            <std_coroutine_handle_SymTask_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, address_).cloned()).is_null());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<SymTask_promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise(field!(this, address_).cloned())
                .reinterpret_cast::<SymTask_promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_SymTask_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_SymTask_promise_type_ {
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
thread_local!(
    pub static __cpp2rust_noop_promise_5: Value<std_noop_coroutine_promise> =
        Rc::new(RefCell::new(<std_noop_coroutine_promise>::default()));
);
pub fn noop_coroutine_6() -> std_coroutine_handle_std_noop_coroutine_promise_ {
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_never {}
impl std_suspend_never {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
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
thread_local!(
    pub static ready_7: Value<CxxVector<std_coroutine_handle_void_>> = {
        let __static: Value<CxxVector<std_coroutine_handle_void_>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<std_coroutine_handle_void_>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct(__v.as_pointer(), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                ready_7.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn drain_8() {
    'loop_: while !((*ready_7.with(Value::clone).borrow()).empty()) {
        object!(q, CxxVector<std_coroutine_handle_void_>, |q| {
            temporary!(__tmp_0: Value<CxxVector<std_coroutine_handle_void_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_0, CxxVector::construct(__tmp_0.as_pointer(), ()));
                exchange_9(
                    q.clone(),
                    LvalueRef::bind(ready_7.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_0.as_pointer()),
                )
            }
        });
        {
            let __begin2: Value<RandomAccessIterator<std_coroutine_handle_void_>> =
                Rc::new(RefCell::new((*q.borrow()).begin()));
            let __end2: Value<RandomAccessIterator<std_coroutine_handle_void_>> =
                Rc::new(RefCell::new((*q.borrow()).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let h: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(
                    (*(Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .clone(),
                ));
                {
                    std_coroutine_handle_void_::resume(LvalueRef::bind(h.as_pointer()))
                };
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Tick {
    #[offset(0)]
    pub v: i32,
}
impl Tick {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut h: std_coroutine_handle_void_) {
        let this = this.const_cast();
        CxxVector::push_back(
            (ready_7.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, v).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Tick {
    fn default() -> Self {
        { Tick { v: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Noisy {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl Noisy {
    pub fn constructor_1(this: Ptr<Self>, mut n: Ptr<i8>) {
        field!(this, n).write((n).clone());
        printf!(b"+%s ", (n).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Noisy>>) {
        let o = o.const_cast();
        field!(this, n).write(field!(o, n).cloned());
        printf!(b"c%s ", field!(this, n).cloned());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Noisy>) {
        let o = o.as_pointer();
        field!(this, n).write(field!(o, n).cloned());
        printf!(b"m%s ", field!(this, n).cloned());
    }
}
impl Destructible for Noisy {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"-%s ", field!(this, n).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Job_promise_type {}
impl Job_promise_type {
    pub fn operator_new(mut n: usize) -> AnyPtr {
        return libcc2rs::c_malloc(n);
    }
    pub fn operator_delete(mut p: AnyPtr) {
        libcc2rs::c_free((p).clone());
    }
    pub fn get_return_object_on_allocation_failure() -> Job {
        return <Job>::default();
    }
    pub fn get_return_object(this: LvalueRef<Self>) -> Job {
        let this = this.as_pointer();
        return <Job>::default();
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::terminate();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Job {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Shared {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(40)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Shared {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Shared>) {
        let _a0 = _a0.as_pointer();
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x).write(0);
        field!(this, s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
}
pub fn add_10(s: LvalueRef<Shared>, mut n: i32) -> Job {
    let s = s.as_pointer();
    let __promise = Ptr::alloc(<Job_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &s;
                let _ = &n;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_1: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_0: Ptr<std_suspend_never> = temporary!(
                            __tmp_1 = Rc::new(RefCell::new({
                                Job_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_0).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_0 = __awaiter_0.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_2: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_0).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_3: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_1: Ptr< Tick >  = temporary!(__tmp_3 = Rc::new(RefCell::new(Tick { v : n , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_1 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_1 = __awaiter_1.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_4: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_1 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) } ;
{ field!(s, x).with_mut(|__v| *__v = *__v + __rhs) } } ;
{ temporary!(__tmp_8: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));match (temporary!(__tmp_6 = Rc::new(RefCell::new({ let mut __tmp_7 = { { let __awaiter_2: Ptr< Tick >  = temporary!(__tmp_8 = Rc::new(RefCell::new(Tick { v : n , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_2 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_2 = __awaiter_2.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_9: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_2 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_2 ).clone()) , ) } ) }  }; i32::format_into( __tmp_7  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() } ))),) { (__tmp_5,) => { {field!(s, s).with_mut(|__v: &mut Vec<i8>| __v.append_chars(( *__tmp_5.upgrade().deref()  ).chars()));} } } } ;
{ temporary!(__tmp_10: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_3: Ptr< Tick >  = temporary!(__tmp_10 = Rc::new(RefCell::new(Tick { v : n , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_3 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_3 = __awaiter_3.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_11: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_3 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_3 ).clone()) , ) } ) } ;
{ ({ ((*s.upgrade().deref()) . v ).element( 0_usize  ) }) .with_mut(|__v| *__v = *__v + __rhs) } } ;
{ temporary!(__tmp_12: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs =  { field!(s, x).read()  } * { { let __awaiter_4: Ptr< Tick >  = temporary!(__tmp_12 = Rc::new(RefCell::new(Tick { v : 1 , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_4 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_4 = __awaiter_4.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_13: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_4 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_4 ).clone()) , ) } ) }  }  ;
(  { throwing_vector_at_11 ( LvalueRef ::bind ( field_ptr!(s , v) ) , 1_usize , ) }   ).as_pointer() .write( __rhs ) } ;
{ temporary!(__tmp_15: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let mut __tmp_14 = { { let __awaiter_5: Ptr< Tick >  = temporary!(__tmp_15 = Rc::new(RefCell::new(Tick { v : n , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_5 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_5 = __awaiter_5.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_16: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_5 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_5 ).clone()) , ) } ) }  }; CxxVector::push_back((field_ptr!(s , v) ).bind_lvalue(),  __tmp_14  ) } } ;
} ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_17: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_6: Ptr<std_suspend_never> = temporary!(
                            __tmp_17 = Rc::new(RefCell::new({
                                Job_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_6).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_6 = __awaiter_6.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_18: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_6).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_6).clone()))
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct ChanTask_promise_type_Echo {
    #[offset(0)]
    pub v: i32,
}
impl ChanTask_promise_type_Echo {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_pointer();
    }
    pub fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, v).read() * 2;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct ChanTask_promise_type {
    #[offset(0)]
    #[byte_size(8)]
    pub c: Ptr<Chan>,
    #[offset(8)]
    pub n: i32,
}
impl ChanTask_promise_type {
    pub fn constructor_1(this: Ptr<Self>, c: LvalueRef<Chan>, mut n: i32) {
        let c = c.as_pointer();
        field!(this, c).write((c).clone());
        field!(this, n).write(n);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        c: LvalueRef<Chan>,
        mut n: i32,
        x: LvalueRef<Const<Noisy>>,
    ) {
        let c = c.as_pointer();
        let x = x.const_cast();
        field!(this, c).write((c).clone());
        field!(this, n).write(n);
        printf!(b"promise(%s) ", field!(x, n).cloned());
    }
    pub fn get_return_object(this: LvalueRef<Self>) -> ChanTask {
        let this = this.as_pointer();
        return ChanTask {
            h: ({
                std_coroutine_handle_ChanTask_promise_type_::from_promise(LvalueRef::bind(
                    (this).clone(),
                ))
            }),
        };
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"final ");
        return <std_suspend_always>::default();
    }
    pub fn yield_value_6(
        this: LvalueRef<Self>,
        p: ParameterObject<(Value<i32>, Value<Ptr<i8>>)>,
    ) -> std_suspend_always {
        let p = p.as_pointer();
        let this = this.as_pointer();
        printf!(
            b"yield %d %s ",
            *(*p.upgrade().deref()).0.borrow(),
            (*(*p.upgrade().deref()).1.borrow()).clone()
        );
        return <std_suspend_always>::default();
    }
    pub fn yield_value_7(this: LvalueRef<Self>, mut v: i32) -> ChanTask_promise_type_Echo {
        let this = this.as_pointer();
        return ChanTask_promise_type_Echo { v: v };
    }
    pub fn return_value(this: LvalueRef<Self>, p: ParameterObject<(Value<i32>, Value<i32>)>) {
        let p = p.as_pointer();
        let this = this.as_pointer();
        field!(this, n)
            .write({ (*(*p.upgrade().deref()).0.borrow()) * (*(*p.upgrade().deref()).1.borrow()) });
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"unhandled ");
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct ChanTask {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_ChanTask_promise_type_,
}
impl ChanTask {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for ChanTask {
    fn default() -> Self {
        {
            ChanTask {
                h: <std_coroutine_handle_ChanTask_promise_type_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Chan {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Chan_VTable>,
    #[offset(8)]
    pub id: i32,
}
pub struct Chan_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Chan>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Chan>),
    pub __destroy: fn(Ptr<Chan>),
    pub run: fn(LvalueRef<Chan>, i32, ParameterObject<Noisy>) -> ChanTask,
}
impl Chan {
    const __VTABLE_0: Chan_VTable = Chan_VTable {
        __type: TypeInfo::of::<Chan>(c"4Chan"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this, __a0, __a1| Chan::run(LvalueRef::bind(__this.as_pointer()), __a0, __a1),
    };
    pub fn run_virtual(this: LvalueRef<Chan>, __a0: i32, __a1: ParameterObject<Noisy>) -> ChanTask {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this, __a0, __a1)
    }
}
impl Chan {
    fn delete_virtual(__p: Ptr<Chan>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Chan {
    fn destroy_virtual(this: LvalueRef<Chan>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Chan {
    pub fn run(this: LvalueRef<Self>, n: i32, x: ParameterObject<Noisy>) -> ChanTask {
        let x = x.as_pointer();
        let this = this.as_pointer();
        let n: Value<i32> = Rc::new(RefCell::new(n));
        let x = {
            let __p = Ptr::alloc(<Noisy as ZeroInitialization>::zero_init());
            Noisy::constructor_3(__p.clone(), RvalueRef::bind((x).clone()));
            __p
        };
        let __promise = {
            let __p = Ptr::alloc(<ChanTask_promise_type as ZeroInitialization>::zero_init());
            ChanTask_promise_type::constructor_2(
                __p.clone(),
                LvalueRef::bind((this).clone()),
                { *n.borrow() },
                LvalueRef::bind((x).clone()),
            );
            __p
        };
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
        let __object =
            { ChanTask_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
        ::libcc2rs::coroutine::start(&__frame, {
            let __frame = __frame.clone();
            async move {
                {
                    let _owned_x = ::libcc2rs::coroutine::OnDrop::new({
                        let x = x.clone();
                        move || {
                            {
                                let __p = (x).clone();
                                if !__p.is_null() {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                                        __p.clone(),
                                    ));
                                    __p.delete();
                                }
                            };
                        }
                    });
                    let _ = &n;
                    let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                        let __promise = __promise.clone();
                        move || {
                            __promise.delete();
                        }
                    });
                    {
                        temporary!(__tmp_19: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_7: Ptr<std_suspend_always> = temporary!(
                                __tmp_19 = Rc::new(RefCell::new({
                                    ChanTask_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_always::await_ready(LvalueRef::bind(
                                    (__awaiter_7).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_7 = __awaiter_7.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_20: Value<std_coroutine_handle_ChanTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_always::await_suspend(
                                                    LvalueRef::bind((__awaiter_7).clone()),
                                                    {
                                                        std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(  { std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            ({
                                std_suspend_always::await_resume(LvalueRef::bind(
                                    (__awaiter_7).clone(),
                                ))
                            })
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(local, Noisy::constructor_1(Ptr::<i8 >::from_string_literal(b"local" ) )); ;
;
{ temporary!(__tmp_22: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_21: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_8: Ptr< std_suspend_always >  = temporary!(__tmp_21 = Rc::new(RefCell::new(  { temporary!(__tmp_22 = Rc::new(RefCell::new((Rc::new(RefCell::new( {  *n.borrow()   } )), Rc::new(RefCell::new( field!(x, n).cloned()  ))) ))); ChanTask_promise_type::yield_value_6 ( LvalueRef::bind((__promise ).clone()) , ParameterObject::bind(__tmp_22.as_pointer()) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_8 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_8 = __awaiter_8.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_23: Value<std_coroutine_handle_ChanTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_8 ).clone()) ,   { std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(  { std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_8 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_24: Value<ChanTask_promise_type_Echo > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_9: Ptr< ChanTask_promise_type_Echo >  = temporary!(__tmp_24 = Rc::new(RefCell::new(  { ChanTask_promise_type::yield_value_7 ( LvalueRef::bind((__promise ).clone()) , 21 , ) }   ))) ;if !(  { ChanTask_promise_type_Echo::await_ready ( LvalueRef::bind((__awaiter_9 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_9 = __awaiter_9.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_25: Value<std_coroutine_handle_ChanTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { ChanTask_promise_type_Echo::await_suspend ( LvalueRef::bind((__awaiter_9 ).clone()) ,   { std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(  { std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { ChanTask_promise_type_Echo::await_resume ( LvalueRef::bind((__awaiter_9 ).clone()) , ) } ) } ;
{ field!(this , id).with_mut(|__v| *__v = *__v + __rhs) } } ;
{ temporary!(__tmp_26: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_26 = Rc::new(RefCell::new((Rc::new(RefCell::new( field!(this , id).read()  )), Rc::new(RefCell::new( {  *n.borrow()   } ))) ))); ChanTask_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) , ParameterObject::bind(__tmp_26.as_pointer()) , ) }   } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                            {
                                ChanTask_promise_type::unhandled_exception(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_27: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_10: Ptr<std_suspend_always> = temporary!(
                                __tmp_27 = Rc::new(RefCell::new({
                                    ChanTask_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_always::await_ready(LvalueRef::bind(
                                    (__awaiter_10).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_10 = __awaiter_10.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_28: Value<std_coroutine_handle_ChanTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_always::await_suspend(
                                                    LvalueRef::bind((__awaiter_10).clone()),
                                                    {
                                                        std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(  { std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            ({
                                std_suspend_always::await_resume(LvalueRef::bind(
                                    (__awaiter_10).clone(),
                                ))
                            })
                        }
                    };
                }
            }
        });
        __object
    }
    pub fn thrower(this: LvalueRef<Self>, mut n: i32) -> ChanTask {
        let this = this.as_pointer();
        let __promise = {
            let __p = Ptr::alloc(<ChanTask_promise_type as ZeroInitialization>::zero_init());
            ChanTask_promise_type::constructor_1(__p.clone(), LvalueRef::bind((this).clone()), n);
            __p
        };
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
        let __object =
            { ChanTask_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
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
                        temporary!(__tmp_29: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_11: Ptr<std_suspend_always> = temporary!(
                                __tmp_29 = Rc::new(RefCell::new({
                                    ChanTask_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_always::await_ready(LvalueRef::bind(
                                    (__awaiter_11).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_11 = __awaiter_11.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_30: Value<std_coroutine_handle_ChanTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_always::await_suspend(
                                                    LvalueRef::bind((__awaiter_11).clone()),
                                                    {
                                                        std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(  { std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            ({
                                std_suspend_always::await_resume(LvalueRef::bind(
                                    (__awaiter_11).clone(),
                                ))
                            })
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_32: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_31: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_12: Ptr< std_suspend_always >  = temporary!(__tmp_31 = Rc::new(RefCell::new(  { temporary!(__tmp_32 = Rc::new(RefCell::new((Rc::new(RefCell::new( n  )), Rc::new(RefCell::new( Ptr::<i8 >::from_string_literal(b"t" )  ))) ))); ChanTask_promise_type::yield_value_6 ( LvalueRef::bind((__promise ).clone()) , ParameterObject::bind(__tmp_32.as_pointer()) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_12 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_12 = __awaiter_12.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_33: Value<std_coroutine_handle_ChanTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_12 ).clone()) ,   { std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(  { std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_12 ).clone()) , ) } ) } } ;
::libcc2rs::throw(Ptr::alloc( 1 ) , "int", [("i", |__p| Box::new(__p)), ]) ;
} ; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                            {
                                ChanTask_promise_type::unhandled_exception(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_34: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_13: Ptr<std_suspend_always> = temporary!(
                                __tmp_34 = Rc::new(RefCell::new({
                                    ChanTask_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_always::await_ready(LvalueRef::bind(
                                    (__awaiter_13).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_13 = __awaiter_13.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_35: Value<std_coroutine_handle_ChanTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_always::await_suspend(
                                                    LvalueRef::bind((__awaiter_13).clone()),
                                                    {
                                                        std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_35 = Rc::new(RefCell::new(  { std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            ({
                                std_suspend_always::await_resume(LvalueRef::bind(
                                    (__awaiter_13).clone(),
                                ))
                            })
                        }
                    };
                }
            }
        });
        __object
    }
    pub fn stat(mut a: i32, mut b: i32) -> Job {
        let __promise = Ptr::alloc(<Job_promise_type>::default());
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
        let __object =
            { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
        ::libcc2rs::coroutine::start(&__frame, {
            let __frame = __frame.clone();
            async move {
                {
                    let _ = &a;
                    let _ = &b;
                    let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                        let __promise = __promise.clone();
                        move || {
                            __promise.delete();
                        }
                    });
                    {
                        temporary!(__tmp_36: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_14: Ptr<std_suspend_never> = temporary!(
                                __tmp_36 = Rc::new(RefCell::new({
                                    Job_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_never::await_ready(LvalueRef::bind(
                                    (__awaiter_14).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_14 = __awaiter_14.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_37: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_never::await_suspend(
                                                    LvalueRef::bind((__awaiter_14).clone()),
                                                    {
                                                        std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            ({
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    (__awaiter_14).clone(),
                                ))
                            })
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_38: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"stat %d\n" , { let __awaiter_15: Ptr< Tick >  = temporary!(__tmp_38 = Rc::new(RefCell::new(Tick { v : ( a + b ) , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_15 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_15 = __awaiter_15.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_39: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_15 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) } ) } ;
} ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                            {
                                Job_promise_type::unhandled_exception(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_40: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_16: Ptr<std_suspend_never> = temporary!(
                                __tmp_40 = Rc::new(RefCell::new({
                                    Job_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_never::await_ready(LvalueRef::bind(
                                    (__awaiter_16).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_16 = __awaiter_16.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_41: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_never::await_suspend(
                                                    LvalueRef::bind((__awaiter_16).clone()),
                                                    {
                                                        std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            ({
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    (__awaiter_16).clone(),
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
        field!(this, __vptr).write(VPtr::new(&Chan::__VTABLE_0));
        field!(this, id).write(3);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Chan>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Chan::__VTABLE_0));
        field!(this, id).write(field!(_a0, id).read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub t: Vec<i8>,
}
impl Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn show(this: LvalueRef<Self>, u: ParameterObject<Vec<i8>>) -> Job {
        let u = u.as_pointer();
        let this = this.as_pointer();
        let u = Ptr::alloc(u.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let __promise = Ptr::alloc(<Job_promise_type>::default());
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
        let __object =
            { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
        ::libcc2rs::coroutine::start(&__frame, {
            let __frame = __frame.clone();
            async move {
                {
                    let _owned_u = ::libcc2rs::coroutine::OnDrop::new({
                        let u = u.clone();
                        move || {
                            {
                                let __p = (u).clone();
                                if !__p.is_null() {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                                        __p.clone(),
                                    ));
                                    __p.delete();
                                }
                            };
                        }
                    });
                    let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                        let __promise = __promise.clone();
                        move || {
                            __promise.delete();
                        }
                    });
                    {
                        temporary!(__tmp_42: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_17: Ptr<std_suspend_never> = temporary!(
                                __tmp_42 = Rc::new(RefCell::new({
                                    Job_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_never::await_ready(LvalueRef::bind(
                                    (__awaiter_17).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_17 = __awaiter_17.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_43: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_never::await_suspend(
                                                    LvalueRef::bind((__awaiter_17).clone()),
                                                    {
                                                        std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            ({
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    (__awaiter_17).clone(),
                                ))
                            })
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_44: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_18: Ptr< Tick >  = temporary!(__tmp_44 = Rc::new(RefCell::new(Tick { v : 0 , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_18 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_18 = __awaiter_18.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_45: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_18 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_18 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_46: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{field!(this , t) .write( (temporary!(__tmp_46 = Rc::new(RefCell::new({let mut __s =  field!(this , t).cloned()  ; __s.append_chars(( *u.upgrade().deref()  ).chars()); __s} ))) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
} } ;
{let mut __bytes = ( field_ref!(this , t).decay()   ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
} ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                            {
                                Job_promise_type::unhandled_exception(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_47: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_19: Ptr<std_suspend_never> = temporary!(
                                __tmp_47 = Rc::new(RefCell::new({
                                    Job_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_never::await_ready(LvalueRef::bind(
                                    (__awaiter_19).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_19 = __awaiter_19.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_48: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_never::await_suspend(
                                                    LvalueRef::bind((__awaiter_19).clone()),
                                                    {
                                                        std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_48 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            ({
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    (__awaiter_19).clone(),
                                ))
                            })
                        }
                    };
                }
            }
        });
        __object
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, t).write(field!(_a0, t).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, t)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, t).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, t)));
            }
        });
    }
}
pub fn all_12(a_0: Tick, a_1: Tick, a_2: Tick) -> Job {
    let a_0: Value<Tick> = Rc::new(RefCell::new(a_0));
    let a_1: Value<Tick> = Rc::new(RefCell::new(a_1));
    let a_2: Value<Tick> = Rc::new(RefCell::new(a_2));
    let __promise = Ptr::alloc(<Job_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &a_0;
                let _ = &a_1;
                let _ = &a_2;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_49: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_20: Ptr<std_suspend_never> = temporary!(
                            __tmp_49 = Rc::new(RefCell::new({
                                Job_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_20).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_20 = __awaiter_20.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_50: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_20).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_50 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_20).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let mut sum : i32 =   { let __awaiter_21: Ptr< Tick >  = a_0 .as_pointer() ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_21 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_21 = __awaiter_21.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_51: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_21 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_21 ).clone()) , ) } ) } + ( { let __awaiter_22: Ptr< Tick >  = a_1 .as_pointer() ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_22 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_22 = __awaiter_22.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_52: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_22 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_22 ).clone()) , ) } ) } + { let __awaiter_23: Ptr< Tick >  = a_2 .as_pointer() ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_23 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_23 = __awaiter_23.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_53: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_23 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_23 ).clone()) , ) } ) } )   ;
;
;
printf!( b"sum %d\n" , sum ) ;
{ & (   { let __awaiter_24: Ptr< Tick >  = a_0 .as_pointer() ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_24 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_24 = __awaiter_24.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_54: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_24 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_24 ).clone()) , ) } ) }   ) ;
{ & (   { let __awaiter_25: Ptr< Tick >  = a_1 .as_pointer() ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_25 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_25 = __awaiter_25.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_55: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_25 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_25 ).clone()) , ) } ) }   ) ;
& (   { let __awaiter_26: Ptr< Tick >  = a_2 .as_pointer() ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_26 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_26 = __awaiter_26.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_56: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_26 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_26 ).clone()) , ) } ) }   ) } } ;
{let mut __bytes = (Ptr::<i8 >::from_string_literal(b"done" ) ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
} ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_57: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_27: Ptr<std_suspend_never> = temporary!(
                            __tmp_57 = Rc::new(RefCell::new({
                                Job_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_27).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_27 = __awaiter_27.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_58: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_27).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_27).clone()))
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Pairs {}
impl Pairs {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_pointer();
    }
    pub fn await_resume(
        this: LvalueRef<Self>,
        __return: Ptr<
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_59: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__return.clone(), RvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(4 ))) ), Ptr::<i8 >::from_string_literal(b"four" ) )
        };
        return;
    }
}
pub fn trailing_13(mut n: Ptr<i8>) -> Job {
    let __promise = Ptr::alloc(<Job_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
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
                    temporary!(__tmp_60: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_28: Ptr<std_suspend_never> = temporary!(
                            __tmp_60 = Rc::new(RefCell::new({
                                Job_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_28).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_28 = __awaiter_28.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_61: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_28).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_28).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(__decomp_14,  std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  , |__decomp_14| { temporary!(__tmp_62: Value<Pairs > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_29: Ptr< Pairs >  = temporary!(__tmp_62 = Rc::new(RefCell::new(<Pairs >::default() ))) ;if !(  { Pairs::await_ready ( LvalueRef::bind((__awaiter_29 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_29 = __awaiter_29.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_63: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Pairs::await_suspend ( LvalueRef::bind((__awaiter_29 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Pairs::await_resume ( LvalueRef::bind((__awaiter_29 ).clone()) , __decomp_14.clone() , ) } ) }  }); ;
let i : Ptr< i32 > = (  { get_3 ( RvalueRef ::bind ( __decomp_14 .as_pointer() ) , ) }   ).as_pointer() ;
;
let s : Ptr< Vec<i8> > = (  { get_4 ( RvalueRef ::bind ( __decomp_14 .as_pointer() ) , ) }   ).as_pointer() ;
;
;
temporary!(__tmp_64: Value<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()))); let __decomp_15 : Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = { temporary!(__tmp_65: Value<Pairs > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_64, { let __awaiter_30: Ptr< Pairs >  = temporary!(__tmp_65 = Rc::new(RefCell::new(<Pairs >::default() ))) ;if !(  { Pairs::await_ready ( LvalueRef::bind((__awaiter_30 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_30 = __awaiter_30.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_66: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Pairs::await_suspend ( LvalueRef::bind((__awaiter_30 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_66 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Pairs::await_resume ( LvalueRef::bind((__awaiter_30 ).clone()) , __tmp_64.as_pointer() , ) } ) } ) } ;
;
let j : Ptr< i32 > = (  { get_3 ( RvalueRef ::bind ( (__decomp_15 ).clone() ) , ) }   ).as_pointer() ;
;
let t : Ptr< Vec<i8> > = (  { get_4 ( RvalueRef ::bind ( (__decomp_15 ).clone() ) , ) }   ).as_pointer() ;
;
;
printf!( b"%s %d %s %d %s\n" , (n ).clone() ,  i.read()  ,  s .decay()  ,  j.read()  ,  t .decay()  ) ;
} ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_67: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_31: Ptr<std_suspend_never> = temporary!(
                            __tmp_67 = Rc::new(RefCell::new({
                                Job_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_31).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_31 = __awaiter_31.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_68: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_31).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_68 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_31).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
pub fn arrays_16(a: ParameterObject<Box<[i32]>>, r: Ptr<i32>) -> Job {
    let a = a.as_pointer();
    let a = {
        let __p = Ptr::alloc(<Box<[i32]> as ZeroInitialization>::zero_init());
        {
            (__p.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (__p.clone()).decay();
            for __i in 0..3 {
                Constructor::construct(__p.offset(__i), ((a.decay()).offset(__i).bind_rvalue(),));
            }
        };
        __p
    };
    let __promise = Ptr::alloc(<Job_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned_a = ::libcc2rs::coroutine::OnDrop::new({
                    let a = a.clone();
                    move || {
                        a.delete();
                    }
                });
                let _ = &r;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_69: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_32: Ptr<std_suspend_never> = temporary!(
                            __tmp_69 = Rc::new(RefCell::new({
                                Job_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_32).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_32 = __awaiter_32.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_70: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_32).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_70 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_32).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let loc : Value<Box<[ Box<[ i32 ]> ]> > = Rc::new(RefCell::new(Box::<[_]>::from( [ Box::<[_]>::from( [ 1 , 2 , ] ) , Box::<[_]>::from( [ 3 , 4 , ] ) , ] ) )) ;
;
;
{ ;
let __begin1 : Value<Ptr< Box<[ i32 ]> > > = Rc::new(RefCell::new(loc .decay() )) ;
;
;
let __end1 : Value<Ptr< Box<[ i32 ]> > > = Rc::new(RefCell::new(loc .decay() . offset ( ( 2_i64 ) as isize ) )) ;
;
;
'loop_: for _ in Iterator::new( (__begin1 .as_pointer() ).bind_lvalue() , (__end1 .as_pointer() ).bind_lvalue_const() ) { let row : Ptr< i32 > = (*__begin1.borrow()) .decay() ;
;
;
{ ;
let __begin2 : Value<Ptr< i32 > > = Rc::new(RefCell::new((row ).clone())) ;
;
;
let __end2 : Value<Ptr< i32 > > = Rc::new(RefCell::new(row . offset ( ( 2_i64 ) as isize ) )) ;
;
;
'loop_: for _ in Iterator::new( (__begin2 .as_pointer() ).bind_lvalue() , (__end2 .as_pointer() ).bind_lvalue_const() ) { let mut x : i32 =   (*__begin2.borrow()) .read()   ;
;
;
{ temporary!(__tmp_71: Value<Tick > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_33: Ptr< Tick >  = temporary!(__tmp_71 = Rc::new(RefCell::new(Tick { v : 0 , } ))) ;if !(  { Tick::await_ready ( LvalueRef::bind((__awaiter_33 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_33 = __awaiter_33.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_72: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Tick::await_suspend ( LvalueRef::bind((__awaiter_33 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Tick::await_resume ( LvalueRef::bind((__awaiter_33 ).clone()) , ) } ) } } ;
{ elem!(a .decay(), 1_usize ).with_mut(|__v| *__v = *__v + x ) } ;
{ elem!(r , 0 ) .with_mut(|__v| *__v = *__v + x ) } ;
} } } } printf!( b"%d %d\n" ,   elem!(a .decay(), 1_usize ) .read()   ,   elem!(r , 0 ) .read()   ) ;
} ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_73: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_34: Ptr<std_suspend_never> = temporary!(
                            __tmp_73 = Rc::new(RefCell::new({
                                Job_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_34).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_34 = __awaiter_34.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_74: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_34).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_34).clone()))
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct SymTask_promise_type_F {}
impl SymTask_promise_type_F {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        h: std_coroutine_handle_SymTask_promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_SymTask_promise_type_> = Rc::new(RefCell::new(h));
        return field!(
            ({
                std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(h.as_pointer()))
            })
            .as_pointer(),
            cont
        )
        .cloned();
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
pub struct SymTask_promise_type {
    #[offset(0)]
    #[byte_size(8)]
    pub cont: std_coroutine_handle_void_,
    #[offset(8)]
    pub v: i32,
}
impl SymTask_promise_type {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<SymTask>) {
        let this = this.as_pointer();
        SymTask::constructor_1(__return.clone(), {
            std_coroutine_handle_SymTask_promise_type_::from_promise(LvalueRef::bind(
                (this).clone(),
            ))
        });
        return;
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> SymTask_promise_type_F {
        let this = this.as_pointer();
        return <SymTask_promise_type_F>::default();
    }
    pub fn return_value(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        field!(this, v).write(x);
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::terminate();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, cont).write({ temporary!(__tmp_75: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(  { noop_coroutine_6 ( ) }   )))) , ) }   } );
        field!(this, v).write(0);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct SymTask {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_SymTask_promise_type_,
}
impl SymTask {
    pub fn constructor_1(this: Ptr<Self>, mut h: std_coroutine_handle_SymTask_promise_type_) {
        field!(this, h).write((h).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<SymTask>) {
        let o = o.as_pointer();
        field!(this, h).write({ temporary!(__tmp_76: Value<std_coroutine_handle_SymTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_76 = Rc::new(RefCell::new(<std_coroutine_handle_SymTask_promise_type_ >::default() ))); exchange_17 ( LvalueRef ::bind ( field_ptr!(o , h) ) , RvalueRef ::bind ( __tmp_76.as_pointer() ) , ) }   } );
    }
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_SymTask_promise_type_ {
        let this = this.as_pointer();
        field!(
            ({
                std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    this, h
                )))
            })
            .as_pointer(),
            cont
        )
        .write((c).clone());
        return field!(this, h).cloned();
    }
    pub fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(
            ({
                std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    this, h
                )))
            })
            .as_pointer(),
            v
        )
        .read();
    }
}
impl Destructible for SymTask {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if {
            std_coroutine_handle_SymTask_promise_type_::to_bool(LvalueRef::bind(field_ptr!(
                this, h
            )))
        } {
            {
                std_coroutine_handle_SymTask_promise_type_::destroy(LvalueRef::bind(field_ptr!(
                    this, h
                )))
            };
        }
    }
}
pub fn depth_18(__return: Ptr<SymTask>, mut n: i32) {
    let __promise = {
        let __p = Ptr::alloc(<SymTask_promise_type as ZeroInitialization>::zero_init());
        SymTask_promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    {
        SymTask_promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    };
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
                    temporary!(__tmp_77: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_35: Ptr<std_suspend_always> = temporary!(
                            __tmp_77 = Rc::new(RefCell::new({
                                SymTask_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_35).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_35 = __awaiter_35.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_78: Value<std_coroutine_handle_SymTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_35).clone()),
                                                {
                                                    std_coroutine_handle_SymTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_78 = Rc::new(RefCell::new(  { std_coroutine_handle_SymTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_35).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { if   n == 0   {   { SymTask_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) , 0 , ) }   ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} { temporary!(__tmp_79: Value<SymTask > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { SymTask_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) ,   1 + { let __awaiter_36: Ptr< SymTask >  = temporary!(__tmp_79,   { depth_18 ( __tmp_79.as_pointer() ,   n - 1   , ) }   ) ;if !(  { SymTask::await_ready ( LvalueRef::bind((__awaiter_36 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_36 = __awaiter_36.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_81: Value<std_coroutine_handle_SymTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_80: Value<std_coroutine_handle_SymTask_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_coroutine_handle_SymTask_promise_type_::address ( LvalueRef::bind(temporary!(__tmp_80 = Rc::new(RefCell::new(  { SymTask::await_suspend ( LvalueRef::bind((__awaiter_36 ).clone()) ,   { std_coroutine_handle_SymTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(  { std_coroutine_handle_SymTask_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   )))) , ) }   } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { SymTask::await_resume ( LvalueRef::bind((__awaiter_36 ).clone()) , ) } ) }   , ) }   } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            SymTask_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_82: Value<SymTask_promise_type_F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_37: Ptr<SymTask_promise_type_F> = temporary!(
                            __tmp_82 = Rc::new(RefCell::new({
                                SymTask_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            SymTask_promise_type_F::await_ready(LvalueRef::bind(
                                (__awaiter_37).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_37 = __awaiter_37.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_83: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_83 = Rc::new(RefCell::new({
                                                        SymTask_promise_type_F::await_suspend(
                                                            LvalueRef::bind((__awaiter_37).clone()),
                                                            {
                                                                std_coroutine_handle_SymTask_promise_type_::from_address ( __frame.clone() , )
                                                            },
                                                        )
                                                    }))
                                                ),
                                            ))
                                        }
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            SymTask_promise_type_F::await_resume(LvalueRef::bind(
                                (__awaiter_37).clone(),
                            ))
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
    object!(s, Shared::constructor_1());
    {
        add_10(LvalueRef::bind(s.as_pointer()), 1)
    };
    {
        add_10(LvalueRef::bind(s.as_pointer()), 10)
    };
    {
        drain_8()
    };
    printf!(
        b"%d %s %d %d %zu\n",
        { (*s.borrow()).x },
        field_ref!(s.as_pointer(), s).decay(),
        ({ ((*s.borrow()).v).element(0_usize) }).read(),
        ({ ((*s.borrow()).v).element(1_usize) }).read(),
        ((*s.borrow()).v).size()
    );
    object!(c, Chan::constructor_1());
    {
        let t: Value<ChanTask> = Rc::new(RefCell::new({
            temporary!(__tmp_84: Value<Noisy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = c.as_pointer();
                temporary!(
                    __tmp_84,
                    Noisy::constructor_1(
                        __tmp_84.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"arg")
                    )
                );
                Chan::run(
                    LvalueRef::bind(__object),
                    7,
                    ParameterObject::bind(__tmp_84.as_pointer()),
                )
            }
        }));
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        'loop_: while !({
            std_coroutine_handle_ChanTask_promise_type_::done(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        }) {
            {
                std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(field_ptr!(
                    t.as_pointer(),
                    h
                )))
            };
        }
        printf!(
            b"%d %d\n",
            field!(
                ({
                    std_coroutine_handle_ChanTask_promise_type_::promise(LvalueRef::bind(
                        field_ptr!(t.as_pointer(), h),
                    ))
                })
                .as_pointer(),
                n
            )
            .read(),
            ({
                (field!(
                    ({
                        std_coroutine_handle_ChanTask_promise_type_::promise(LvalueRef::bind(
                            field_ptr!(t.as_pointer(), h),
                        ))
                    })
                    .as_pointer(),
                    c
                )
                .cloned())
                .clone()
            } == { c.as_pointer() }) as i32
        );
        {
            std_coroutine_handle_ChanTask_promise_type_::destroy(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        };
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    {
        let t: Value<ChanTask> = Rc::new(RefCell::new({
            temporary!(__tmp_85: Value<Noisy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = c.as_pointer();
                temporary!(
                    __tmp_85,
                    Noisy::constructor_1(
                        __tmp_85.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"arg2")
                    )
                );
                Chan::run(
                    LvalueRef::bind(__object),
                    8,
                    ParameterObject::bind(__tmp_85.as_pointer()),
                )
            }
        }));
        {
            std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        };
        {
            std_coroutine_handle_ChanTask_promise_type_::destroy(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        };
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    {
        let t: Value<ChanTask> = Rc::new(RefCell::new({
            Chan::thrower(LvalueRef::bind(c.as_pointer()), 8)
        }));
        {
            std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        };
        {
            std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        };
        printf!(
            b"%d\n",
            ({
                std_coroutine_handle_ChanTask_promise_type_::done(LvalueRef::bind(field_ptr!(
                    t.as_pointer(),
                    h
                )))
            }) as i32
        );
        {
            std_coroutine_handle_ChanTask_promise_type_::destroy(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                h
            )))
        };
    }
    ({ Chan::stat(1, 5) });
    {
        drain_8()
    };
    let b: Value<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___> =
        Rc::new(RefCell::new(
            Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                t: {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                },
            },
        ));
    let _dtor_b = DestroyGuard::new(&b);
    {
        temporary!(__tmp_86: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_86 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Box_std_basic_string_char__std_char_traits_char___std_allocator_char___::show(
                LvalueRef::bind(b.as_pointer()),
                ParameterObject::bind(__tmp_86.as_pointer()),
            )
        }
    };
    {
        drain_8()
    };
    {
        all_12(Tick { v: 1 }, Tick { v: 2 }, Tick { v: 3 })
    };
    {
        drain_8()
    };
    let mut fp: FnPtr<fn(Ptr<i8>) -> Job> = FnPtr::<fn(Ptr<i8>) -> Job>::new(trailing_13);
    {
        fp.call(Ptr::<i8>::from_string_literal(b"ptr"))
    };
    let r: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([5, 6])));
    {
        temporary!(__tmp_87: Value<Box<[i32]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_87 = Rc::new(RefCell::new(Box::<[i32]>::from([1, 2, 3,]))));
            arrays_16(ParameterObject::bind(__tmp_87.as_pointer()), r.decay())
        }
    };
    {
        drain_8()
    };
    object!(d, SymTask, |d| ({ depth_18(d.clone(), 2000,) }));
    {
        std_coroutine_handle_SymTask_promise_type_::resume(LvalueRef::bind(field_ptr!(
            d.as_pointer(),
            h
        )))
    };
    printf!(
        b"%d\n",
        field!(
            ({
                std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    d.as_pointer(),
                    h
                )))
            })
            .as_pointer(),
            v
        )
        .read()
    );
    0
}
pub fn exchange_9(
    __return: Ptr<CxxVector<std_coroutine_handle_void_>>,
    object: LvalueRef<CxxVector<std_coroutine_handle_void_>>,
    value: RvalueRef<CxxVector<std_coroutine_handle_void_>>,
) {
    let object = object.as_pointer();
    let value = value.as_pointer();
    object!(old, CxxVector<std_coroutine_handle_void_>, |old| {
        CxxVector::construct(old.clone(), (((object).clone()).bind_rvalue(),))
    });
    MoveAssignable::move_assign(
        ((object).clone()).bind_lvalue(),
        ((value).clone()).bind_rvalue(),
    )
    .as_pointer();
    CxxVector::construct(__return.clone(), ((old.as_pointer()).bind_rvalue(),));
    return;
}
pub fn exchange_17(
    object: LvalueRef<std_coroutine_handle_SymTask_promise_type_>,
    value: RvalueRef<std_coroutine_handle_SymTask_promise_type_>,
) -> std_coroutine_handle_SymTask_promise_type_ {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: std_coroutine_handle_SymTask_promise_type_ = (*object.upgrade().deref()).clone();
    object.write({ (*value.upgrade().deref()).clone() });
    return old;
}
pub fn current_new_handler_19() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_20.with(|v| v.as_pointer()));
}
pub fn get_new_handler_21() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_19() }).as_pointer().read();
}
thread_local!(
    static handler_20: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_22(
    self_: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    mut n: usize,
) -> Ptr<std_coroutine_handle_void_> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(8usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_23()
        };
    }
    return <CxxAllocator<std_coroutine_handle_void_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing_allocator_allocate_24(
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
            throwing___throw_bad_alloc_23()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_out_of_range_25(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_23() {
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
pub fn throwing_operator_New_26(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_21() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_23()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn allocator_operator_EqualEqual_27(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_28(
    _a0: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn throwing_vector_at_11(self_: LvalueRef<CxxVector<i32>>, mut n: usize) -> LvalueRef<i32> {
    let self_ = self_.as_pointer();
    if { n } >= { (*self_.upgrade().deref()).size() } {
        {
            temporary!(__tmp_89: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                throwing___throw_out_of_range_25(
                    temporary!(
                        __tmp_88 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = (Ptr::<i8>::from_string_literal(
                                            b"vector::_M_range_check: __n (which is ",
                                        ))
                                        .to_c_bytes();
                                        __s.extend_from_slice(
                                            &(*temporary!(
                                                __tmp_89 = Rc::new(RefCell::new(
                                                    u64::format_into(
                                                        n as u64,
                                                        &mut std::fmt::NumBuffer::new()
                                                    )
                                                    .bytes()
                                                    .map(|__b| __b as i8)
                                                    .chain([0])
                                                    .collect::<Vec<_>>()
                                                ))
                                            )
                                            .upgrade()
                                            .deref()),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(
                                        b") >= this->size() (which is ",
                                    ))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*temporary!(
                                        __tmp_90 = Rc::new(RefCell::new(
                                            u64::format_into(
                                                { ((*self_.upgrade().deref()).size()) as u64 },
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as i8)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                    )
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b")"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    )
                    .decay(),
                )
            }
        };
    }
    return LvalueRef::bind({ (*self_.upgrade().deref()).element(n) });
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_coroutine_handle_void_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_coroutine_handle_void_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_noop_promise_5.with(|_| ());
    let _ = ready_7.with(|_| ());
}
