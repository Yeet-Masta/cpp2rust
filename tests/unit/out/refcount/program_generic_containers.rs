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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0__1__2__3_ {}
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<u32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<u32> >, ) { let base = base.as_pointer(); Constructor::construct( field_ptr!(this, base_) , (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<u32> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<u32 >> { let this = this.const_cast(); object!(position,  RandomAccessIterator<u32>  , |position| Constructor::construct( position.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((position .as_pointer() ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (Indirection::indirection((position .as_pointer() ).bind_lvalue_const())).const_cast() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > { let this = this.as_pointer(); PrefixDecrement::prefix_decrement((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : i64 , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > { let this = this.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new(   n as isize    )); SubtractionAssignment::subtraction_assignment((field_ptr!(this , base_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ { type DifferenceType = i64 ; type ValueType = u32 ; type Pointer = Ptr< u32 > ; type Reference = LvalueRef<Const<u32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: Ptr<i8>,
        rest_3: RvalueRef<f64>,
        rest_4: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest_3 = rest_3.as_pointer();
        let rest_4 = rest_4.as_pointer();
        std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            (rest_2).clone(),
            RvalueRef::bind((rest_3).clone()),
            RvalueRef::bind((rest_4).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_,
    #[offset(24)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_ {}
impl std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: Ptr<i8>,
        rest_2: RvalueRef<f64>,
        rest_3: RvalueRef<i8>,
    ) {
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_2__double__char_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_2__double__char_,
    #[offset(16)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_ {}
impl std___cpp2rust_tuple_elements_2__double__char_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<f64>,
        rest: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_3__char_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_2__double__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3__char_,
    #[offset(8)]
    pub element: f64,
}
impl std___cpp2rust_tuple_elements_2__double__char_ {}
impl std___cpp2rust_tuple_elements_3__char_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_4_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_4_,
    #[offset(0)]
    pub element: i8,
}
impl std___cpp2rust_tuple_elements_3__char_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_4_ {}
impl std___cpp2rust_tuple_elements_4_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_4_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_4_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_3__char_>,
) -> LvalueRef<i8> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__double__char_>,
) -> LvalueRef<f64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_>,
) -> LvalueRef<Ptr<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int__const_char_ptr__double__char_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: Ptr<i8>,
        values_2: RvalueRef<f64>,
        values_3: RvalueRef<i8>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_2 = values_2.as_pointer();
        let values_3 = values_3.as_pointer();
        std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            (values_1).clone(),
            RvalueRef::bind((values_2).clone()),
            RvalueRef::bind((values_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__const_char_ptr__double__char__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_tuple_int__const_char_ptr__double__char_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_,
}
pub fn get_5(t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>) -> LvalueRef<i8> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_1(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(field_ptr!(t, __elements), __base), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_6(t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>) -> LvalueRef<f64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_7(t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>) -> LvalueRef<Ptr<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_8(t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn make_tuple_9(
    values_0: RvalueRef<i32>,
    values_1: Ptr<i8>,
    values_2: RvalueRef<f64>,
    values_3: RvalueRef<i8>,
) -> std_tuple_int__const_char_ptr__double__char_ {
    let values_0 = values_0.as_pointer();
    let values_2 = values_2.as_pointer();
    let values_3 = values_3.as_pointer();
    return {
        let __v: Value<std_tuple_int__const_char_ptr__double__char_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int__const_char_ptr__double__char_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            (values_1).clone(),
            RvalueRef::bind((values_2).clone()),
            RvalueRef::bind((values_3).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
pub struct std_length_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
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
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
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
impl std_length_error {
    fn delete_virtual(__p: Ptr<std_length_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_length_error>>) {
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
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
pub struct std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_
{}
impl std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ { pub fn operator_call ( this: LvalueRef<Const<Self>> , mut p : Ptr< SList_std_basic_string_char___Node > , ) { let this = this.const_cast(); const _: () = assert!(true, "!is_void<T>::value"); ;
;
const _: () = assert!(  40usize > 0_usize   , "sizeof(T) > 0"); ;
;
{ let __p = (p ).clone() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { pub  fn constructor_4_1(this: Ptr<Self>, mut p: Ptr< SList_std_basic_string_char___Node > , _a1: LvalueRef<std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ >, _a2: TrueType , ) { let _a1 = _a1.as_pointer(); let _a2 : Value<TrueType >  = Rc::new(RefCell::new(_a2)) ;
field!(this, pointer_).write((p ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<SList_std_basic_string_char___Node>,
}
impl std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< SList_std_basic_string_char___Node > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< SList_std_basic_string_char___Node > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ > = Rc::new(RefCell::new(<std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ >::default() )) ;
;
;
std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< SList_std_basic_string_char___Node > , ) { let this = this.as_pointer(); let mut old : Ptr< SList_std_basic_string_char___Node > = field!(this , pointer_).cloned() ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) {   { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) }   ;
} } pub fn __assign_8_struct_SList_class_std_basic_string_char____Node_ptr_struct_std_default_delete_struct_SList_class_std_basic_string_char____Node__1 ( this: LvalueRef<Self> , mut p : Ptr< SList_std_basic_string_char___Node > , _a1: LvalueRef<std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ >, ) { let this = this.as_pointer(); let _a1 = _a1.as_pointer();   { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__reset ( LvalueRef::bind(this.clone()) , (p ).clone() , ) }   ;
} }
impl Default for std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { fn default() -> Self { { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { pointer_ : Ptr::<SList_std_basic_string_char___Node>::null() , } } } }
impl std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { pub  fn construct_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ >::default() ); } }
impl std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { pub  fn constructor_3_2(this: Ptr<Self>, mut p: Ptr< SList_std_basic_string_char___Node > , ) { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ , }
impl std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { pub  fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ >, ) { let other = other.as_pointer(); std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::constructor_4_1(field_ptr!(this, data_),   { std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< SList_std_basic_string_char___Node > { let this = this.const_cast(); return field!(field!(this , data_), pointer_).cloned() ;
} pub fn get ( this: LvalueRef<Const<Self>> , ) -> Ptr< SList_std_basic_string_char___Node > { let this = this.const_cast(); return field!(field!(this , data_), pointer_).cloned() ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( field!(field!(this , data_), pointer_).cloned() ).is_null() ) ;
} pub fn release ( this: LvalueRef<Self> , ) -> Ptr< SList_std_basic_string_char___Node > { let this = this.as_pointer(); let mut p : Ptr< SList_std_basic_string_char___Node > = field!(field!(this , data_), pointer_).cloned() ;
;
;
field!(field!(this , data_), pointer_) .write( Ptr::<SList_std_basic_string_char___Node>::null() ) ;
return p ;
} }
impl Destructible for std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(field!(this , data_), pointer_).cloned() ).is_null() ) {   { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , ) }   ;
} field!(field!(this , data_), pointer_) .write( Ptr::<SList_std_basic_string_char___Node>::null() ) ;
} }
impl MoveAssignable for std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ >, ) -> LvalueRef<std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); let other = other.as_pointer();   { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__assign_8_struct_SList_class_std_basic_string_char____Node_ptr_struct_std_default_delete_struct_SList_class_std_basic_string_char____Node__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn make_unique_11(
    __return: Ptr< std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ >,
    args: RvalueRef<SList_std_basic_string_char___Node>,
) {
    let args = args.as_pointer();
    std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_3_2(__return.clone(), { let __p = Ptr::alloc(<SList_std_basic_string_char___Node  as ZeroInitialization>::zero_init()); SList_std_basic_string_char___Node::constructor_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
__p } ) ;
    return;
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct SmallVec_Tracker__2_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    buf_: Box<[u8]>,
    #[offset(8)]
    #[byte_size(8)]
    d_: Ptr<Tracker>,
    #[offset(16)]
    n_: usize,
    #[offset(24)]
    c_: usize,
}
impl SmallVec_Tracker__2_ {
    fn heap(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { field!(this, d_).cloned() } != {
            array_field_ptr!(this, buf_).reinterpret_cast::<Tracker>()
        };
    }
    fn grow(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: usize = (field!(this, c_).read()).wrapping_mul(2_usize);
        let mut p: Ptr<Tracker> =
            ({ throwing_operator_New_12((c as u64).wrapping_mul(4usize as u64) as usize) })
                .reinterpret_cast::<Tracker>();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, n_).read() {
                'for_body: {
                    {
                        let __p = ((p.offset((i) as isize)).to_any()).reinterpret_cast::<Tracker>();
                        Tracker::constructor_3(
                            __p.clone(),
                            RvalueRef::bind(field!(this, d_).cloned().offset((i) as isize)),
                        );
                        __p
                    };
                    {
                        <Tracker as Destructible>::destroy(LvalueRef::bind(
                            field!(this, d_).cloned().offset((i) as isize),
                        ))
                    };
                }
                i.prefix_inc();
            }
        }
        if { SmallVec_Tracker__2_::heap(LvalueRef::bind(this.clone())) } {
            libcc2rs::c_free((field!(this, d_).cloned()).to_any());
        }
        field!(this, d_).write((p).clone());
        field!(this, c_).write(c);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, buf_).write((0..8).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, d_).write(array_field_ptr!(this, buf_).reinterpret_cast::<Tracker>());
        field!(this, n_).write(0_usize);
        field!(this, c_).write(2_u64 as usize);
    }
    pub fn begin(this: LvalueRef<Self>) -> Ptr<Tracker> {
        let this = this.as_pointer();
        return field!(this, d_).cloned();
    }
    pub fn end(this: LvalueRef<Self>) -> Ptr<Tracker> {
        let this = this.as_pointer();
        return field!(this, d_)
            .cloned()
            .offset((field!(this, n_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, n_).read();
    }
    pub fn inlined(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ SmallVec_Tracker__2_::heap(LvalueRef::bind(this.clone())) });
    }
    pub fn emplace_back_6_int_ref(this: LvalueRef<Self>, a: LvalueRef<i32>) -> LvalueRef<Tracker> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if field!(this, n_).read() == field!(this, c_).read() {
            {
                SmallVec_Tracker__2_::grow(LvalueRef::bind(this.clone()))
            };
        }
        return LvalueRef::bind({
            let __p = ((field!(this, d_)
                .cloned()
                .offset((field!(this, n_).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<Tracker>();
            Tracker::constructor_1(__p.clone(), a.read());
            __p
        });
    }
}
impl Destructible for SmallVec_Tracker__2_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, n_).read() {
                'for_body: {
                    {
                        <Tracker as Destructible>::destroy(LvalueRef::bind(
                            field!(this, d_).cloned().offset((i) as isize),
                        ))
                    };
                }
                i.prefix_inc();
            }
        }
        if { SmallVec_Tracker__2_::heap(LvalueRef::bind(this.clone())) } {
            libcc2rs::c_free((field!(this, d_).cloned()).to_any());
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(40)]
pub struct SList_std_basic_string_char___Node { #[offset(0)] #[byte_size(32)] pub v : Vec<i8> , #[offset(32)] #[byte_size(8)] pub next : std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ , }
impl SList_std_basic_string_char___Node {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<SList_std_basic_string_char___Node>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write(field!(_a0, v).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(field_ptr!(this, next), RvalueRef::bind(field_ptr!(_a0 , next) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, next)));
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
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::construct_1(field_ptr!(this, next)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, next)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct SList_std_basic_string_char___iterator {
    #[offset(0)]
    #[byte_size(8)]
    p_: Ptr<SList_std_basic_string_char___Node>,
}
impl SList_std_basic_string_char___iterator {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<SList_std_basic_string_char___Node>) {
        field!(this, p_).write((p).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(field!(this, p_).cloned(), v).as_pointer());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        return field_ref!(field!(this, p_).cloned(), v).as_pointer();
    }
    pub fn operator_inc_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<SList_std_basic_string_char___iterator> {
        let this = this.as_pointer();
        let __rhs = {
            std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::get ( LvalueRef::bind(field_ptr!(field!(this , p_).cloned() , next) ) , )
        };
        field!(this, p_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<SList_std_basic_string_char___iterator>>,
    ) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, p_).cloned() } == { field!(o, p_).cloned() };
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<SList_std_basic_string_char___iterator>>,
    ) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return !({
            SList_std_basic_string_char___iterator::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((o).clone()),
            )
        });
    }
}
impl IteratorTraits for SList_std_basic_string_char___iterator {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct SList_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] h_ : std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ , #[offset(8)] n_ : usize , }
impl SList_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn push(this: LvalueRef<Self>, v: ParameterObject<Vec<i8>>) {
        let v = v.as_pointer();
        let this = this.as_pointer();
        {
            temporary!(__tmp_3: Value<SList_std_basic_string_char___Node > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_2, {
                    temporary!(__tmp_3, {
                        (field_ptr!(__tmp_3.as_pointer(), v))
                            .write(v.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                        let _unwind = ::libcc2rs::UnwindGuard::new({
                            let __field = field_ptr!(__tmp_3.as_pointer(), v);
                            move || {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __field.offset(0),
                                ));
                            }
                        });
                        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(field_ptr!(__tmp_3.as_pointer(), next), RvalueRef::bind(field_ptr!(this , h_) )) ;
                        let _unwind = ::libcc2rs::UnwindGuard::new({
                            let __field = field_ptr!(__tmp_3.as_pointer(), next);
                            move || {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __field.offset(0),
                                ));
                            }
                        });
                    });
                    make_unique_11(__tmp_2.as_pointer(), RvalueRef::bind(__tmp_3.as_pointer()))
                });
                assign!(*field_ptr!(this, h_) = RvalueRef(__tmp_2))
            }
        };
        field!(this, n_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn reverse(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(r, std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::construct_1());
        'loop_: while {
            std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::to_bool ( LvalueRef::bind(field_ptr!(this , h_) ) , )
        } {
            object!(n, std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(RvalueRef::bind(field_ptr!(  { std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , h_) ) , ) }   , next) )));
            assign!(
                *field_ptr!(
                    {
                        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , h_) ) , )
                    },
                    next
                ) = RvalueRef(r)
            );
            assign!(r = RvalueRef(*field_ptr!(this, h_)));
            assign!(*field_ptr!(this, h_) = RvalueRef(n));
        }
        assign!(*field_ptr!(this, h_) = RvalueRef(r));
    }
    pub fn begin(this: LvalueRef<Self>) -> SList_std_basic_string_char___iterator {
        let this = this.as_pointer();
        return {
            let __v: Value<SList_std_basic_string_char___iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            SList_std_basic_string_char___iterator::constructor_1(__v.as_pointer(), {
                std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::get ( LvalueRef::bind(field_ptr!(this , h_) ) , )
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(this: LvalueRef<Self>) -> SList_std_basic_string_char___iterator {
        let this = this.as_pointer();
        return {
            let __v: Value<SList_std_basic_string_char___iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            SList_std_basic_string_char___iterator::constructor_1(
                __v.as_pointer(),
                Ptr::<SList_std_basic_string_char___Node>::null(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<SList_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(field_ptr!(this, h_), RvalueRef::bind(field_ptr!(_a0 , h_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, h_)));
            }
        });
        field!(this, n_).write({ (*_a0.upgrade().deref()).n_ });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::construct_1(field_ptr!(this, h_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, h_)));
            }
        });
        field!(this, n_).write(0_usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct TypeList_int_ref__char_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct TypeList_int__char_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Map_TypeList_int_ref__char_ref___std_remove_reference_ {}
pub fn eachImpl_15(
    t: RvalueRef<std_tuple_int__const_char_ptr__double__char_>,
    f: RvalueRef<FnPtr<Generic>>,
    mut _a2: std_integer_sequence_unsigned_long__0__1__2__3_,
) {
    let t = t.as_pointer();
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(usize, LvalueRef<Const<i32>>)>(3)
                .call(
                    0_u64 as usize,
                    LvalueRef::bind(({ get_8(LvalueRef::bind((t).clone())) }).as_pointer()),
                )
        };
        {
            {
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(usize, LvalueRef<Const<Ptr<i8>>>)>(2)
                    .call(
                        1_u64 as usize,
                        LvalueRef::bind(({ get_7(LvalueRef::bind((t).clone())) }).as_pointer()),
                    )
            };
            {
                {
                    ({ (*f.upgrade().deref()).clone() })
                        .spec::<fn(usize, LvalueRef<Const<f64>>)>(1)
                        .call(
                            2_u64 as usize,
                            LvalueRef::bind(({ get_6(LvalueRef::bind((t).clone())) }).as_pointer()),
                        )
                };
                {
                    ({ (*f.upgrade().deref()).clone() })
                        .spec::<fn(usize, LvalueRef<Const<i8>>)>(0)
                        .call(
                            3_u64 as usize,
                            LvalueRef::bind(({ get_5(LvalueRef::bind((t).clone())) }).as_pointer()),
                        )
                }
            }
        }
    };
}
pub fn each_16(
    t: RvalueRef<std_tuple_int__const_char_ptr__double__char_>,
    f: RvalueRef<FnPtr<Generic>>,
) {
    let t = t.as_pointer();
    let f = f.as_pointer();
    {
        eachImpl_15(
            RvalueRef::bind((t).clone()),
            RvalueRef::bind((f).clone()),
            <std_integer_sequence_unsigned_long__0__1__2__3_>::default(),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Tracker {
    #[offset(0)]
    pub v: i32,
}
impl Tracker {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        (*live_17.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Tracker>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        (*live_17.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Tracker>) {
        let o = o.as_pointer();
        field!(this, v).write({ temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_4 = Rc::new(RefCell::new(- 1_i32 ))); exchange_18 ( LvalueRef ::bind ( field_ptr!(o , v) ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , ) }   } );
        (*live_17.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<Tracker>) -> LvalueRef<Tracker> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, v)).bind_lvalue(),
            (field_ptr!(o, v)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Tracker {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*live_17.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
impl CopyAssignable for Tracker {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Tracker::constructor_2(LvalueRef::bind(src.const_cast()))
        );
        Tracker::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for Tracker {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Tracker::constructor_3(RvalueRef::bind(src.as_pointer()))
        );
        Tracker::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
thread_local!(
    pub static live_17: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn operator_add_19(
    __return: Ptr<BigInt>,
    a: LvalueRef<Const<BigInt>>,
    b: LvalueRef<Const<BigInt>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    let r: Ptr<BigInt> = __return.clone();
    BigInt::constructor_1(__return.clone(), 0_u64);
    let _returned_r = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    CxxVector::clear((field_ptr!(r, d_)).bind_lvalue());
    let mut c: u64 = 0_u64;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            (libcc2rs::max({ (((*a.upgrade().deref()).d_).size()) as u64 }, {
                (((*b.upgrade().deref()).d_).size()) as u64
            })) as usize
        }) || (c != 0)
        {
            'for_body: {
                if { i } < { ((*a.upgrade().deref()).d_).size() } {
                    c = {
                        (c).wrapping_add(
                            (({ ((*a.upgrade().deref()).d_).element(i) }).read()) as u64,
                        )
                    };
                }
                if { i } < { ((*b.upgrade().deref()).d_).size() } {
                    c = {
                        (c).wrapping_add(
                            (({ ((*b.upgrade().deref()).d_).element(i) }).read()) as u64,
                        )
                    };
                }
                CxxVector::push_back(
                    (field_ptr!(r, d_)).bind_lvalue(),
                    ((c).wrapping_rem(1000000000_u64)) as u32,
                );
                c = { (c).wrapping_div(1000000000_u64) };
            }
            i.prefix_inc();
        }
    }
    _returned_r.release();
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct BigInt {
    #[offset(0)]
    #[byte_size(24)]
    d_: CxxVector<u32>,
}
impl BigInt {
    fn trim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (((*this.upgrade().deref()).d_).size() > 1_usize)
            && (!((({ ((*this.upgrade().deref()).d_).back() }).read()) != 0))
        {
            CxxVector::pop_back((field_ptr!(this, d_)).bind_lvalue());
        }
    }
    pub fn constructor_1(this: Ptr<Self>, mut v: u64) {
        CxxVector::construct(field_ptr!(this, d_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, d_)));
            }
        });
        let mut __do_while = true;
        'loop_: while __do_while || (v != 0) {
            __do_while = false;
            CxxVector::push_back(
                (field_ptr!(this, d_)).bind_lvalue(),
                ((v).wrapping_rem(1000000000_u64)) as u32,
            );
            v = { (v).wrapping_div(1000000000_u64) };
        }
    }
    pub fn operator_mul_assign(this: LvalueRef<Self>, mut m: u32) -> LvalueRef<BigInt> {
        let this = this.as_pointer();
        let mut c: u64 = 0_u64;
        {
            let __begin1: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).d_).begin()));
            let __end1: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).d_).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let x: Ptr<u32> =
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                c = { (c).wrapping_add(((x.read()) as u64).wrapping_mul(m as u64)) };
                x.write(((c).wrapping_rem(1000000000_u64)) as u32);
                c = { (c).wrapping_div(1000000000_u64) };
            }
        }
        if c != 0 {
            CxxVector::push_back((field_ptr!(this, d_)).bind_lvalue(), c as u32);
        }
        ({ BigInt::trim(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn str(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let s: Value<Vec<i8>> = Rc::new(RefCell::new(
            u32::format_into(
                ({ ((*this.upgrade().deref()).d_).back() }).read(),
                &mut std::fmt::NumBuffer::new(),
            )
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>(),
        ));
        let _dtor_s = DestroyGuard::new(&s);
        {
            let it : Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > = Rc::new(RefCell::new(  { next_20 (   { vector_rbegin_21 ( LvalueRef ::bind ( field_ptr!(this , d_) ) , ) }   , 1_i64 , ) }   )) ;
            'loop_: while {
                temporary!(__tmp_5: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                !({
                    temporary!(
                        __tmp_5 = Rc::new(RefCell::new({
                            vector_rend_22(LvalueRef::bind(field_ptr!(this, d_)))
                        }))
                    );
                    operator_eq_0(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_5.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    let p : Value<Vec<i8> > = Rc::new(RefCell::new(u32::format_into(  (  { std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) }   ).const_cast().read()   , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() )) ;
                    let _dtor_p = DestroyGuard::new(&p);
                    {
                        temporary!(__tmp_7: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let mut __tmp_6 = {
                                {
                                    let mut __s = {
                                        let __v: Value<Vec<i8>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            temporary!(
                                                __tmp_7 = Rc::new(RefCell::new(
                                                    CxxAllocator::zero_init()
                                                ))
                                            );
                                            throwing_basic_string_construct_23(
                                                __v.as_pointer(),
                                                { (9_usize).wrapping_sub((*p.borrow()).len() - 1) },
                                                '0' as i8,
                                                LvalueRef::bind(__tmp_7.as_pointer()),
                                            )
                                        };
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    };
                                    __s.append_chars((*p.borrow()).chars());
                                    __s
                                }
                            };
                            (*s.borrow_mut()).append_chars((__tmp_6).chars());
                        }
                    };
                }
                std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ :: operator_inc_8 ( LvalueRef::bind(it .as_pointer() ) , ) ;
            }
        }
        __return.write((*s.borrow_mut()).take_chars());
        return;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<BigInt>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, d_), ((field_ptr!(_a0, d_)).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, d_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Guard {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl Guard {
    pub fn constructor_1(this: Ptr<Self>, mut n: Ptr<i8>) {
        field!(this, n).write((n).clone());
    }
}
impl Destructible for Guard {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('~' as i8));
                };
                {
                    let mut __tmp_8 = { field!(this, n).cloned() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_8)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
    }
}
pub fn risky_24(mut d: i32) -> i32 {
    object!(
        g,
        Guard::constructor_1(Ptr::<i8>::from_string_literal(b"risky"))
    );
    if d == 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                std_out_of_range::constructor_2(
                    __p.clone(),
                    Ptr::<i8>::from_string_literal(b"deep"),
                );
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
    match ::libcc2rs::catch::<i32>(&["St11logic_error"], || {
        object!(
            h,
            Guard::constructor_1(Ptr::<i8>::from_string_literal(b"inner"))
        );
        return ::libcc2rs::Flow::Return(({ risky_24(d - 1) }) + 1);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_logic_error>>("St11logic_error") {
                let e: Ptr<std_logic_error> = (__thrown).clone();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('c' as i8));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(d));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
                if d < 2 {
                    ::libcc2rs::rethrow();
                }
                return d * 10;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(v, SmallVec_Tracker__2_::constructor_1());
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while (*i.borrow()) < 5 {
                'for_body: {
                    {
                        SmallVec_Tracker__2_::emplace_back_6_int_ref(
                            LvalueRef::bind(v.as_pointer()),
                            LvalueRef::bind(i.as_pointer()),
                        )
                    };
                }
                (*i.borrow_mut()).prefix_inc();
            }
        }
        let mut s: i32 = 0;
        {
            let __begin1: Value<Ptr<Tracker>> = Rc::new(RefCell::new({
                SmallVec_Tracker__2_::begin(LvalueRef::bind(v.as_pointer()))
            }));
            let __end1: Value<Ptr<Tracker>> = Rc::new(RefCell::new({
                SmallVec_Tracker__2_::end(LvalueRef::bind(v.as_pointer()))
            }));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let t: Ptr<Tracker> = (*__begin1.borrow()).clone();
                s += field!(t, v).read();
            }
        }
        {
            {
                match (
                    match (
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(s));
                            libcc2rs::cout()
                        },
                        {
                            ({ SmallVec_Tracker__2_::size(LvalueRef::bind(v.as_pointer())) }) as u64
                        },
                    ) {
                        (__tmp_10, mut __tmp_11) => {
                            __tmp_10.with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                            (__tmp_10).clone()
                        }
                    },
                    { { SmallVec_Tracker__2_::inlined(LvalueRef::bind(v.as_pointer())) } },
                ) {
                    (__tmp_9, mut __tmp_12) => {
                        __tmp_9.with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                    }
                };
                {
                    let mut __tmp_13 = { live_17.with(|rc| *rc.borrow()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_13));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    {
        {
            let mut __tmp_14 = { live_17.with(|rc| *rc.borrow()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        l,
        SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1()
    );
    {
        temporary!(__tmp_16: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_15: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_15 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_16 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"c"),
                        Ptr::<i8>::from_string_literal(b"b"),
                        Ptr::<i8>::from_string_literal(b"a"),
                    ])))
                )
                .decay(),
                3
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
            {
                temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_17 = Rc::new(RefCell::new({
                            let mut __bytes = (s).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::push(
                        LvalueRef::bind(l.as_pointer()),
                        ParameterObject::bind(__tmp_17.as_pointer()),
                    )
                }
            };
        }
    }
    ({
        SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::reverse(
            LvalueRef::bind(l.as_pointer()),
        )
    });
    {
        let __begin1: Value<SList_std_basic_string_char___iterator> = Rc::new(RefCell::new({
            SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin(
                LvalueRef::bind(l.as_pointer()),
            )
        }));
        let __end1: Value<SList_std_basic_string_char___iterator> = Rc::new(RefCell::new({
            SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                LvalueRef::bind(l.as_pointer()),
            )
        }));
        'loop_: while {
            SList_std_basic_string_char___iterator::operator_ne(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let s: Ptr<Vec<i8>> = ({
                    SList_std_basic_string_char___iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .as_pointer();
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*s.upgrade().deref())))
                    });
                };
            }
            SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        temporary!(__tmp_22: Value<SList_std_basic_string_char___iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<SList_std_basic_string_char___iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<SList_std_basic_string_char___iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_20 = {
                            ({
                                distance_25(
                                    {
                                        SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(l .as_pointer() ) , )
                                    },
                                    {
                                        SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(l .as_pointer() ) , )
                                    },
                                )
                            }) as i64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_20));
                        libcc2rs::cout()
                    },
                    {
                        {
                            let __object = temporary!(
                                __tmp_22 = Rc::new(RefCell::new({
                                    find_26(
                                        {
                                            SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(l .as_pointer() ) , )
                                        },
                                        {
                                            SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(l .as_pointer() ) , )
                                        },
                                        Ptr::<i8>::from_string_literal(b"b"),
                                    )
                                }))
                            );
                            temporary!(
                                __tmp_23 = Rc::new(RefCell::new({
                                    SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(l .as_pointer() ) , )
                                }))
                            );
                            SList_std_basic_string_char___iterator::operator_ne(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(__tmp_23.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_19, mut __tmp_21) => {
                        __tmp_19.with_mut(|__v: &mut Stream| __v.put(__tmp_21));
                        (__tmp_19).clone()
                    }
                },
                {
                    (  (  * ( { SList_std_basic_string_char___iterator :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(  { next_27 (   { SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(l .as_pointer() ) , ) }   , 1_isize , ) }   )))) , ) } ) .upgrade().deref()   ).len() - 1  ) as u64
                },
            ) {
                (__tmp_18, mut __tmp_24) => {
                    __tmp_18.with_mut(|__v: &mut Stream| __v.put(__tmp_24));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    const _: () = assert!(
        true,
        "std::is_same_v<Map<TypeList<int &, char &>, std::remove_reference>::type,\n                     TypeList<int, char>>"
    );;
    {
        temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_tuple_int__const_char_ptr__double__char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_26 = Rc::new(RefCell::new({
                    temporary!(__tmp_27 = Rc::new(RefCell::new(1)));
                    temporary!(__tmp_28 = Rc::new(RefCell::new(3.5_f64)));
                    temporary!(__tmp_29 = Rc::new(RefCell::new('c' as i8)));
                    make_tuple_9(
                        RvalueRef::bind(__tmp_27.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"two"),
                        RvalueRef::bind(__tmp_28.as_pointer()),
                        RvalueRef::bind(__tmp_29.as_pointer()),
                    )
                }))
            );
            temporary!(
                __tmp_30 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |mut i: usize, x: LvalueRef<Const<i8>>| {
                        let x = x.const_cast();
                        {
                            {
                                {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(i as u64));
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('=' as i8));
                                    }
                                };
                                {
                                    let mut __tmp_31 = { x.read() };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_31));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            }
                        };
                    },
                    |mut i: usize, x: LvalueRef<Const<f64>>| {
                        let x = x.const_cast();
                        {
                            {
                                {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(i as u64));
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('=' as i8));
                                    }
                                };
                                {
                                    let mut __tmp_32 = { x.read() };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_32));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            }
                        };
                    },
                    |mut i: usize, x: LvalueRef<Const<Ptr<i8>>>| {
                        let x = x.const_cast();
                        {
                            {
                                {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(i as u64));
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('=' as i8));
                                    }
                                };
                                {
                                    let mut __tmp_33 = { x.read() };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_33)));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            }
                        };
                    },
                    |mut i: usize, x: LvalueRef<Const<i32>>| {
                        let x = x.const_cast();
                        {
                            {
                                {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(i as u64));
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('=' as i8));
                                    }
                                };
                                {
                                    let mut __tmp_34 = { x.read() };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_34));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            }
                        };
                    }
                )))
            );
            each_16(
                RvalueRef::bind(__tmp_26.as_pointer()),
                RvalueRef::bind(__tmp_30.as_pointer()),
            )
        }
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    object!(f, BigInt::constructor_1(1_u64));
    object!(a, BigInt::constructor_1(0_u64));
    object!(b, BigInt::constructor_1(1_u64));
    {
        let mut i: i32 = 2;
        'loop_: while i <= 30 {
            'for_body: {
                BigInt::operator_mul_assign(LvalueRef::bind(f.as_pointer()), i as u32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while i < 100 {
            'for_body: {
                object!(c, BigInt, |c| operator_add_19(
                    c.clone(),
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                ));
                assign!(a = RvalueRef(b));
                assign!(b = RvalueRef(c));
            }
            i.prefix_inc();
        }
    }
    {
        match (
            {
                {
                    let mut __tmp_36 = {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                BigInt::str(LvalueRef::bind(f.as_pointer()), __v.as_pointer())
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    };
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_36)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        BigInt::str(LvalueRef::bind(a.as_pointer()), __v.as_pointer())
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            },
        ) {
            (__tmp_35, mut __tmp_37) => {
                __tmp_35.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_37)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            let mut __tmp_38 = { { risky_24(3) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_38));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(tv, CxxVector<Tracker>, |tv| {
        temporary!(__tmp_39: Value<Tracker > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::construct(
            tv.clone(),
            (
                3_usize,
                (temporary!(__tmp_39, Tracker::constructor_1(__tmp_39.as_pointer(), 4)))
                    .bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_42: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<Tracker > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (tv.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_40,
                Constructor::construct(
                    __tmp_40.as_pointer(),
                    ((temporary!(__tmp_41, {
                        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                        Addition::addition(
                            __tmp_41.as_pointer(),
                            (temporary!(__tmp_42 = Rc::new(RefCell::new((*tv.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_43, Tracker::constructor_1(__tmp_43.as_pointer(), 8))).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_44: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (tv.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_44,
                Constructor::construct(
                    __tmp_44.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*tv.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_45: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_45 = Rc::new(RefCell::new((*tv.borrow()).begin())));
            temporary!(__tmp_46 = Rc::new(RefCell::new((*tv.borrow()).end())));
            sort_28(
                ParameterObject::bind(__tmp_45.as_pointer()),
                ParameterObject::bind(__tmp_46.as_pointer()),
                lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<Tracker>, y: LvalueRef<Tracker>| -> bool {
                        let x = x.as_pointer();
                        let y = y.as_pointer();
                        return { field!(x, v).read() } > { field!(y, v).read() };
                    },
                    |x: LvalueRef<Tracker>, y: LvalueRef<Const<Tracker>>| -> bool {
                        let x = x.as_pointer();
                        let y = y.const_cast();
                        return { field!(x, v).read() } > { field!(y, v).read() };
                    },
                    |x: LvalueRef<Const<Tracker>>, y: LvalueRef<Tracker>| -> bool {
                        let x = x.const_cast();
                        let y = y.as_pointer();
                        return { field!(x, v).read() } > { field!(y, v).read() };
                    },
                    |x: LvalueRef<Const<Tracker>>, y: LvalueRef<Const<Tracker>>| -> bool {
                        let x = x.const_cast();
                        let y = y.const_cast();
                        return { field!(x, v).read() } > { field!(y, v).read() };
                    }
                ),
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<Tracker>> =
            Rc::new(RefCell::new((*tv.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Tracker>> =
            Rc::new(RefCell::new((*tv.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let t: Ptr<Tracker> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let mut __tmp_47 = { field!(t, v).read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_47));
            };
        }
    }
    {
        {
            let mut __tmp_48 = { live_17.with(|rc| *rc.borrow()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_48));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn advance_by_29(
    it: LvalueRef<SList_std_basic_string_char___iterator>,
    mut n: i64,
    _a2: InputIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind((it).clone()));
        }
        n.prefix_dec();
    }
}
pub fn advance_by_30(
    it: LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ :: operator_add_assign ( LvalueRef::bind((it ).clone()) , n , ) ;
}
pub fn advance_31(
    it: LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_30(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_32(it: LvalueRef<SList_std_basic_string_char___iterator>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_29(LvalueRef::bind((it).clone()), n, InputIteratorTag)
    };
}
pub fn distance_between_33(
    first: SList_std_basic_string_char___iterator,
    last: SList_std_basic_string_char___iterator,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<SList_std_basic_string_char___iterator> = Rc::new(RefCell::new(first));
    let last: Value<SList_std_basic_string_char___iterator> = Rc::new(RefCell::new(last));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        SList_std_basic_string_char___iterator::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            n.prefix_inc();
        }
        SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind(first.as_pointer()));
    }
    return n;
}
pub fn distance_25(
    mut first: SList_std_basic_string_char___iterator,
    mut last: SList_std_basic_string_char___iterator,
) -> isize {
    return { distance_between_33(first, last, InputIteratorTag) };
}pub fn next_20 ( it : std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ , mut n : i64 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____{
    let it : Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >  = Rc::new(RefCell::new(it)) ;
    {
        advance_31(LvalueRef::bind(it.as_pointer()), n)
    };
    return (*it.borrow()).clone();
}
pub fn next_27(
    it: SList_std_basic_string_char___iterator,
    mut n: isize,
) -> SList_std_basic_string_char___iterator {
    let it: Value<SList_std_basic_string_char___iterator> = Rc::new(RefCell::new(it));
    {
        advance_32(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn find_26(
    first: SList_std_basic_string_char___iterator,
    last: SList_std_basic_string_char___iterator,
    value: Ptr<i8>,
) -> SList_std_basic_string_char___iterator {
    let first: Value<SList_std_basic_string_char___iterator> = Rc::new(RefCell::new(first));
    let last: Value<SList_std_basic_string_char___iterator> = Rc::new(RefCell::new(last));
    'loop_: while ({
        SList_std_basic_string_char___iterator::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) && (!(match (({
        SList_std_basic_string_char___iterator::operator_deref(LvalueRef::bind(first.as_pointer()))
    })
    .as_pointer(),)
    {
        (__tmp_49,) => (value).with_c_str(|__s| {
            (*__tmp_49.upgrade().deref())[..(*__tmp_49.upgrade().deref()).len().saturating_sub(1)]
                == *__s
        }),
    })) {
        SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind(first.as_pointer()));
    }
    return (*first.borrow()).clone();
}
pub fn sort_28(
    first: ParameterObject<RandomAccessIterator<Tracker>>,
    last: ParameterObject<RandomAccessIterator<Tracker>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_50: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_50,
                Constructor::construct(
                    __tmp_50.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_51,
                Constructor::construct(
                    __tmp_51.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_34(
                ParameterObject::bind(__tmp_50.as_pointer()),
                ParameterObject::bind(__tmp_51.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn stable_sort_generic_34(
    first: ParameterObject<RandomAccessIterator<Tracker>>,
    last: ParameterObject<RandomAccessIterator<Tracker>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_52: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<Tracker> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_52, Constructor::construct( __tmp_52.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_53, Constructor::construct( __tmp_53.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<Generic> > = comp .as_pointer() ;
} , | a: LvalueRef<Const<Tracker >>, b: LvalueRef<Const<Tracker >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return   { (*comp.upgrade().deref()) .spec::<fn(LvalueRef<Const<Tracker >>,LvalueRef<Const<Tracker >>,) -> bool >(3) .call ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn current_new_handler_35() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_36.with(|v| v.as_pointer()));
}
pub fn get_new_handler_37() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_35() }).as_pointer().read();
}
pub fn exchange_18(object: LvalueRef<i32>, value: RvalueRef<i32>) -> i32 {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: i32 = object.read();
    object.write(value.read());
    return old;
}
thread_local!(
    static handler_36: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_38(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<u32>() as u64)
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<u32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_39()
        };
    }
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_40(
    self_: LvalueRef<CxxAllocator<Tracker>>,
    mut n: usize,
) -> Ptr<Tracker> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(4usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(4usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_39()
        };
    }
    return <CxxAllocator<Tracker> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_length_error_41(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_length_error as ZeroInitialization>::zero_init());
            std_length_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_alloc_39() {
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
pub fn throwing_operator_New_12(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_37() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_39()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn allocator_operator_EqualEqual_42(
    _a0: LvalueRef<Const<CxxAllocator<u32>>>,
    _a1: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn check_memory_of_string_43(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_39()
        };
    }
}
pub fn throwing_basic_string_construct_23(
    __return: Ptr<Vec<i8>>,
    mut n: usize,
    mut c: i8,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    if n >= ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i8>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_41(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_43(n) });
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}pub fn vector_rbegin_21 ( self_: LvalueRef<Const<CxxVector<u32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____{
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_54: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn vector_rend_22 ( self_: LvalueRef<Const<CxxVector<u32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____{
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_55: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).begin() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Tracker {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Tracker::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracker {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Tracker::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl CopyAssignable for std_tuple_int__const_char_ptr__double__char_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr__double__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__const_char_ptr__double__char_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr__double__char_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = live_17.with(|_| ());
}
