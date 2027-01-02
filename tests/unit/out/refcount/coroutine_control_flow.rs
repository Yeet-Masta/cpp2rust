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
pub struct std_default_sentinel_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___false__
{
    type DifferenceType = i64;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = Ptr<std_coroutine_handle_void_>;
    type Reference = LvalueRef<std_coroutine_handle_void_>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___true__
{
    type DifferenceType = i64;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = Ptr<std_coroutine_handle_void_>;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = RandomAccessIteratorTag;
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__double__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<f64>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_0__double__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    pub element: f64,
}
impl std___cpp2rust_tuple_elements_0__double__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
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
impl std___cpp2rust_tuple_elements_0__char__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i8>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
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
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__char__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    pub element: i8,
}
impl std___cpp2rust_tuple_elements_0__char__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__double__int_>,
) -> LvalueRef<f64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__char__int_>,
) -> LvalueRef<i8> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_double__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: LvalueRef<f64>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__double__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_double__int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_double__int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__double__int_,
}
impl std_tuple_char__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: LvalueRef<i8>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__char__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_char__int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_char__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__char__int_,
}
pub fn get_4(t: RvalueRef<std_tuple_double__int_>) -> RvalueRef<f64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_5(t: RvalueRef<std_tuple_double__int_>) -> RvalueRef<i32> {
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
pub fn get_6(t: RvalueRef<std_tuple_char__int_>) -> RvalueRef<i8> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_7(t: RvalueRef<std_tuple_char__int_>) -> RvalueRef<i32> {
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
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<Const<std_coroutine_handle_void_>>,
) -> Ptr<std_coroutine_handle_void_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: RvalueRef<std_coroutine_handle_void_>,
) -> Ptr<std_coroutine_handle_void_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_10(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<Const<std_coroutine_handle_void_>>,
) -> Ptr<std_coroutine_handle_void_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_8(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: RvalueRef<std_coroutine_handle_void_>,
) -> Ptr<std_coroutine_handle_void_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_9(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    mut object: Ptr<std_coroutine_handle_void_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_13(
    __return: Ptr<CxxAllocator<std_coroutine_handle_void_>>,
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_14(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_15(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_16(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_17(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_18(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_coroutine_traits_std_optional_int___std_optional_int___std_optional_int__ {}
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
pub struct std_coroutine_handle_Generator_int__promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Generator_int__promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<Generator_int__promise_type>,
    ) -> std_coroutine_handle_Generator_int__promise_type_ {
        let promise = promise.as_pointer();
        return {
            std_coroutine_handle_Generator_int__promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((promise).clone()).to_any()),
            )
        };
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Generator_int__promise_type_ {
        let mut result: std_coroutine_handle_Generator_int__promise_type_ =
            <std_coroutine_handle_Generator_int__promise_type_>::default();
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
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Generator_int__promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise(field!(this, address_).cloned())
                .reinterpret_cast::<Generator_int__promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_Generator_int__promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Generator_int__promise_type_ {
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
pub struct std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_
{
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn from_promise ( promise: LvalueRef<Generator_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let promise = promise.as_pointer(); return   { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( <AnyPtr as libcc2rs::coroutine::Handle>::from_promise( ( (promise ).clone()  ).to_any()  ) , ) }   ;
} pub fn from_address ( mut address : AnyPtr , ) -> std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let mut result : std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = <std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() ;
;
;
result . address_ = (address ).clone() ;
return result ;
} pub fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = this.const_cast(); return   { std_coroutine_handle_void_::from_address ( field!(this , address_).cloned() , ) }   ;
} pub fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return libcc2rs::coroutine::done( field!(this , address_).cloned()  ) ;
} pub fn resume ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::resume( field!(this , address_).cloned()  ) ;
} pub fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::destroy( field!(this , address_).cloned()  ) ;
} pub fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Generator_std_basic_string_char___promise_type > { let this = this.const_cast(); return LvalueRef ::bind ( libcc2rs::coroutine::promise( field!(this , address_).cloned()  ) .reinterpret_cast::<Generator_std_basic_string_char___promise_type>() ) ;
} }
impl Default for std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { fn default() -> Self { { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { address_ : AnyPtr::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Detached_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Detached_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Detached_promise_type_ {
        let mut result: std_coroutine_handle_Detached_promise_type_ =
            <std_coroutine_handle_Detached_promise_type_>::default();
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
impl Default for std_coroutine_handle_Detached_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Detached_promise_type_ {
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
pub struct std_coroutine_handle_Opt_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Opt_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Opt_promise_type_ {
        let mut result: std_coroutine_handle_Opt_promise_type_ =
            <std_coroutine_handle_Opt_promise_type_>::default();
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
impl Default for std_coroutine_handle_Opt_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Opt_promise_type_ {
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<std_coroutine_handle_void_>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<std_coroutine_handle_void_>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = Ptr<std_coroutine_handle_void_>;
    type Reference = LvalueRef<std_coroutine_handle_void_>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<std_coroutine_handle_void_>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<std_coroutine_handle_void_>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = Ptr<std_coroutine_handle_void_>;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_eq_19(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
pub fn operator_eq_20(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<std_coroutine_handle_void_>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_coroutine_handle_void_>,
}
impl std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<std_coroutine_handle_void_>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<std_coroutine_handle_void_>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_13(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__append_70_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: RvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, slots_).write(field!(other, slots_).cloned());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, first_).write(field!(other, first_).read());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(other, slots_).write(Ptr::<Ptr<std_coroutine_handle_void_>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__iterator ( LvalueRef::bind(this.clone()) , 0_usize , )
        };
    }
    pub fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , )
        };
    }
    pub fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__iterator ( LvalueRef::bind(this.clone()) , field!(this , size_).read() , )
        };
    }
    pub fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__const_iterator ( LvalueRef::bind(this.clone()) , field!(this , size_).read() , )
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn front_41(this: LvalueRef<Self>) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ :: operator_index_37 ( LvalueRef::bind((  this   ).clone()) , 0_usize , ) }   ).as_pointer() ) ;
    }
    pub fn push_back_45(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__link_back ( LvalueRef::bind(this.clone()) ,   { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__new_63_const_struct_std_coroutine_handle_void__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , )
        };
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<std_coroutine_handle_void_>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__link_back ( LvalueRef::bind(this.clone()) ,   { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__new_63_struct_std_coroutine_handle_void_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , )
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__delete ( LvalueRef::bind(this.clone()) ,   elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( field!(this , size_).read() ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   , )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__delete ( LvalueRef::bind(this.clone()) ,   elem!(field!(this , slots_).cloned() ,   field!(this , first_).read() & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   , )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::pop_front ( LvalueRef::bind(this.clone()) , )
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<std_coroutine_handle_void_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_12(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_14(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            };
        } else {
            {
                let position: Value<
                    std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_,
                > = Rc::new(RefCell::new({
                    std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::begin_19 ( LvalueRef::bind((other ).clone()) , )
                }));
                'loop_: while {
                    temporary!(__tmp_0: Value<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        temporary!(
                            __tmp_0 = Rc::new(RefCell::new({
                                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::end_22 ( LvalueRef::bind((other ).clone()) , )
                            }))
                        );
                        operator_eq_19(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_0.as_pointer()),
                        )
                    })
                } {
                    'for_body: {
                        {
                            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , )
                        };
                    }
                    std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ :: operator_inc_7 ( LvalueRef::bind(position .as_pointer() ) , ) ;
                }
            }
            ({
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear ( LvalueRef::bind((other ).clone()) , )
            });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<std_coroutine_handle_void_>> = Ptr::alloc_array(
            (0..({ checked_array_size_21(capacity) }))
                .map(|_| Ptr::<std_coroutine_handle_void_>::null())
                .collect::<Box<[Ptr<std_coroutine_handle_void_>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<std_coroutine_handle_void_>) {
        let this = this.as_pointer();
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__reserve_one ( LvalueRef::bind(this.clone()) , )
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
        last: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_> =
            Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < field!(this, size_).read())
            && (!({
                operator_eq_20(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            }))
        {
            let __rhs = (*({
                std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_::operator_deref(
                    LvalueRef::bind(first.as_pointer()),
                )
            })
            .const_cast()
            .upgrade()
            .deref())
            .clone();
            (  { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ :: operator_index_37 ( LvalueRef::bind((  this   ).clone()) , assigned , ) }   ).as_pointer() .write( __rhs ) ;
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_::operator_inc_7(
                LvalueRef::bind(first.as_pointer()),
            );
        }
        'loop_: while field!(this, size_).read() > assigned {
            {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::pop_back ( LvalueRef::bind(this.clone()) , )
            };
        }
        ({
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__append_70_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true_ ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
        });
    }
    fn __new_63_const_struct_std_coroutine_handle_void__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> Ptr<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_10(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_struct_std_coroutine_handle_void_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_coroutine_handle_void_>,
    ) -> Ptr<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_11(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
        last: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_> =
            Rc::new(RefCell::new(last));
        'loop_: while !({
            operator_eq_20(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).const_cast() ) , )
            };
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_::operator_inc_7(
                LvalueRef::bind(first.as_pointer()),
            );
        }
    }
}
impl Destructible
    for std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear(
                LvalueRef::bind(this.clone()),
            )
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>,
        >,
    ) -> LvalueRef<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_17(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear ( LvalueRef::bind(this.clone()) , )
                };
            }
            ({
                __cpp2rust_copy_allocator_18(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::assign_15_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true__0 ( LvalueRef::bind(this.clone()) ,   { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) -> LvalueRef<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear ( LvalueRef::bind(this.clone()) , )
            };
            if {
                __cpp2rust_takes_memory_15(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_16(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
        return LvalueRef::bind((this).clone());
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
thread_local!(
    pub static nullopt_23: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            LvalueRef::bind((value).clone()),
        );
    }
}
impl std_optional_int_ {
    pub fn constructor_6_2(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__25: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_24::value_(field_ptr!(field_ptr!(this, __base), anon_24))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_or_34_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let other = other.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return anon_24::value_(field_ptr!(field_ptr!(this, __base), anon_24)).read();
        }
        return (other.read()) as i32;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_26: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_24).write({
            let __u: Value<anon_24> =
                Rc::new(RefCell::new(<anon_24 as ZeroInitialization>::zero_init()));
            anon_24::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_24).write({
            let __u: Value<anon_24> =
                Rc::new(RefCell::new(<anon_24 as ZeroInitialization>::zero_init()));
            anon_24::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_24 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_24 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_24: anon_24,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_24).write({
            let __u: Value<anon_24> =
                Rc::new(RefCell::new(<anon_24 as ZeroInitialization>::zero_init()));
            anon_24::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_optional_int_ {}
impl std_optional_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Generator_int__promise_type {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub e: ExceptionPtr,
}
impl Generator_int__promise_type {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<Generator_int_>) {
        let this = this.as_pointer();
        Generator_int_::constructor_2(__return.clone(), {
            std_coroutine_handle_Generator_int__promise_type_::from_promise(LvalueRef::bind(
                (this).clone(),
            ))
        });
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
    pub fn yield_value(this: LvalueRef<Self>, v: LvalueRef<Const<i32>>) -> std_suspend_always {
        let this = this.as_pointer();
        let v = v.const_cast();
        field!(this, value).write((v).clone());
        return <std_suspend_always>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::rethrow();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Generator_int__promise_type>) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write({ (*_a0.upgrade().deref()).value.clone() });
        field!(this, e).write(field!(_a0, e).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(Ptr::<i32>::null());
        field!(this, e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Generator_int__iterator {
    #[offset(0)]
    #[byte_size(8)]
    h: std_coroutine_handle_Generator_int__promise_type_,
}
impl Generator_int__iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut h: std_coroutine_handle_Generator_int__promise_type_,
    ) {
        field!(this, h).write((h).clone());
    }
    pub fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<Generator_int__iterator> {
        let this = this.as_pointer();
        {
            std_coroutine_handle_Generator_int__promise_type_::resume(LvalueRef::bind(field_ptr!(
                this, h
            )))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(
                ({
                    std_coroutine_handle_Generator_int__promise_type_::promise(LvalueRef::bind(
                        field_ptr!(this, h),
                    ))
                })
                .as_pointer(),
                value
            )
            .cloned(),
        );
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, mut _a0: std_default_sentinel_t) -> bool {
        let this = this.const_cast();
        return {
            std_coroutine_handle_Generator_int__promise_type_::done(LvalueRef::bind(field_ptr!(
                this, h
            )))
        };
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Generator_int_ {
    #[offset(0)]
    #[byte_size(8)]
    h: std_coroutine_handle_Generator_int__promise_type_,
}
impl Generator_int_ {
    pub fn begin(this: LvalueRef<Self>) -> Generator_int__iterator {
        let this = this.as_pointer();
        {
            std_coroutine_handle_Generator_int__promise_type_::resume(LvalueRef::bind(field_ptr!(
                this, h
            )))
        };
        return {
            let __v: Value<Generator_int__iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Generator_int__iterator::constructor_1(__v.as_pointer(), field!(this, h).cloned());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(this: LvalueRef<Self>) -> std_default_sentinel_t {
        let this = this.as_pointer();
        return <std_default_sentinel_t>::default();
    }
    fn constructor_2(this: Ptr<Self>, mut h: std_coroutine_handle_Generator_int__promise_type_) {
        field!(this, h).write((h).clone());
    }
}
impl Destructible for Generator_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_coroutine_handle_Generator_int__promise_type_::destroy(LvalueRef::bind(field_ptr!(
                this, h
            )))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Generator_std_basic_string_char___promise_type {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    pub e: ExceptionPtr,
}
impl Generator_std_basic_string_char___promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr<
            Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_pointer();
        Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return.clone(),   { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , ) }   ) ;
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
    pub fn yield_value(this: LvalueRef<Self>, v: LvalueRef<Const<Vec<i8>>>) -> std_suspend_always {
        let this = this.as_pointer();
        let v = v.const_cast();
        field!(this, value).write((v).clone());
        return <std_suspend_always>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::rethrow();
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Generator_std_basic_string_char___promise_type>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write({ (*_a0.upgrade().deref()).value.clone() });
        field!(this, e).write(field!(_a0, e).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(Ptr::<Vec<i8>>::null());
        field!(this, e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Generator_std_basic_string_char___iterator { #[offset(0)] #[byte_size(8)] h : std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Generator_std_basic_string_char___iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut h: std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_,
    ) {
        field!(this, h).write((h).clone());
    }
    pub fn operator_inc(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Generator_std_basic_string_char___iterator> {
        let this = this.as_pointer();
        {
            std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(field_ptr!(this , h) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field!((  { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(field_ptr!(this , h) ) , ) }   ).as_pointer(), value).cloned() ) ;
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, mut _a0: std_default_sentinel_t) -> bool {
        let this = this.const_cast();
        return {
            std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::done ( LvalueRef::bind(field_ptr!(this , h) ) , )
        };
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] h : std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn begin(this: LvalueRef<Self>) -> Generator_std_basic_string_char___iterator {
        let this = this.as_pointer();
        {
            std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(field_ptr!(this , h) ) , )
        };
        return {
            let __v: Value<Generator_std_basic_string_char___iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Generator_std_basic_string_char___iterator::constructor_1(
                __v.as_pointer(),
                field!(this, h).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(this: LvalueRef<Self>) -> std_default_sentinel_t {
        let this = this.as_pointer();
        return <std_default_sentinel_t>::default();
    }
    fn constructor_2(
        this: Ptr<Self>,
        mut h: std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_,
    ) {
        field!(this, h).write((h).clone());
    }
}
impl Destructible
    for Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::destroy ( LvalueRef::bind(field_ptr!(this , h) ) , )
        };
    }
}
pub fn iota_32(__return: Ptr<Generator_int_>, from: i32, mut to: i32) {
    let from: Value<i32> = Rc::new(RefCell::new(from));
    let __promise = {
        let __p = Ptr::alloc(<Generator_int__promise_type as ZeroInitialization>::zero_init());
        Generator_int__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    {
        Generator_int__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &from;
                let _ = &to;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = (__promise).clone();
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
                            __tmp_1 = Rc::new(RefCell::new({
                                Generator_int__promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_0).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_0 = __awaiter_0.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_2: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                {
                                                    std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_0).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { 'loop_: while   (*from.borrow()) != to   { 'for_body: { { temporary!(__tmp_3: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_1: Ptr< std_suspend_always >  = temporary!(__tmp_3 = Rc::new(RefCell::new(  { Generator_int__promise_type::yield_value ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( from .as_pointer() ) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_1 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_1 = __awaiter_1.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_4: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_1 ).clone()) ,   { std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) } } ;
} (*from.borrow_mut()) . prefix_inc () ;
} } ( { Generator_int__promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Generator_int__promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_5: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_2: Ptr<std_suspend_always> = temporary!(
                            __tmp_5 = Rc::new(RefCell::new({
                                Generator_int__promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_2).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_2 = __awaiter_2.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_6: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_2).clone()),
                                                {
                                                    std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Node {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub l: Ptr<Node>,
    #[offset(16)]
    #[byte_size(8)]
    pub r: Ptr<Node>,
}
pub fn walk_33(__return: Ptr<Generator_int_>, mut n: Ptr<Node>) {
    let __promise = {
        let __p = Ptr::alloc(<Generator_int__promise_type as ZeroInitialization>::zero_init());
        Generator_int__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    {
        Generator_int__promise_type::get_return_object(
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
                        {
                            let __p = (__promise).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_7: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_3: Ptr<std_suspend_always> = temporary!(
                            __tmp_7 = Rc::new(RefCell::new({
                                Generator_int__promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_3).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_3 = __awaiter_3.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_8: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_3).clone()),
                                                {
                                                    std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_3).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { if ! ( ! ( n ).is_null() ) {   { Generator_int__promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) }   ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} { temporary!(__tmp_9: Value<Generator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()))); let __range1 : Ptr< Generator_int_ > = temporary!(__tmp_9,   { walk_33 ( __tmp_9.as_pointer() , field!(n , l).cloned() , ) }   ) ;
;
;
let __begin1 : Value<Generator_int__iterator > = Rc::new(RefCell::new(  { Generator_int_::begin ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
;
;
let __end1 : Value<std_default_sentinel_t > = Rc::new(RefCell::new(  { Generator_int_::end ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
;
;
'loop_: while ! (   { Generator_int__iterator :: operator_eq ( LvalueRef::bind(__begin1 .as_pointer() ) , {  *__end1.borrow()   } , ) }   ) { 'for_body: { let v : Value<i32 > = Rc::new(RefCell::new( (  { Generator_int__iterator :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).const_cast().read()  )) ;
;
;
{ temporary!(__tmp_10: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_4: Ptr< std_suspend_always >  = temporary!(__tmp_10 = Rc::new(RefCell::new(  { Generator_int__promise_type::yield_value ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( v .as_pointer() ) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_4 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_4 = __awaiter_4.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_11: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_4 ).clone()) ,   { std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_4 ).clone()) , ) } ) } } ;
} Generator_int__iterator :: operator_inc ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
} } { temporary!(__tmp_12: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_5: Ptr< std_suspend_always >  = temporary!(__tmp_12 = Rc::new(RefCell::new(  { Generator_int__promise_type::yield_value ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( field_ptr!(n , v) ) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_5 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_5 = __awaiter_5.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_13: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_5 ).clone()) ,   { std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_5 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_14: Value<Generator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()))); let __range1 : Ptr< Generator_int_ > = temporary!(__tmp_14,   { walk_33 ( __tmp_14.as_pointer() , field!(n , r).cloned() , ) }   ) ;
;
;
let __begin1 : Value<Generator_int__iterator > = Rc::new(RefCell::new(  { Generator_int_::begin ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
;
;
let __end1 : Value<std_default_sentinel_t > = Rc::new(RefCell::new(  { Generator_int_::end ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
;
;
'loop_: while ! (   { Generator_int__iterator :: operator_eq ( LvalueRef::bind(__begin1 .as_pointer() ) , {  *__end1.borrow()   } , ) }   ) { 'for_body: { let v : Value<i32 > = Rc::new(RefCell::new( (  { Generator_int__iterator :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).const_cast().read()  )) ;
;
;
{ temporary!(__tmp_15: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_6: Ptr< std_suspend_always >  = temporary!(__tmp_15 = Rc::new(RefCell::new(  { Generator_int__promise_type::yield_value ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( v .as_pointer() ) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_6 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_6 = __awaiter_6.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_16: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_6 ).clone()) ,   { std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_6 ).clone()) , ) } ) } } ;
} Generator_int__iterator :: operator_inc ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
} } } ( { Generator_int__promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Generator_int__promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_17: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_7: Ptr<std_suspend_always> = temporary!(
                            __tmp_17 = Rc::new(RefCell::new({
                                Generator_int__promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_7).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_7 = __awaiter_7.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_18: Value<std_coroutine_handle_Generator_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_7).clone()),
                                                {
                                                    std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_7).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn words_34(
    __return: Ptr<Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    v: ParameterObject<CxxVector<Vec<i8>>>,
) {
    let v = v.as_pointer();
    let v = {
        let __p = Ptr::alloc(<CxxVector<Vec<i8>> as ZeroInitialization>::zero_init());
        CxxVector::construct(__p.clone(), (((v).clone()).bind_rvalue(),));
        __p
    };
    let __promise = {
        let __p = Ptr::alloc(
            <Generator_std_basic_string_char___promise_type as ZeroInitialization>::zero_init(),
        );
        Generator_std_basic_string_char___promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    {
        Generator_std_basic_string_char___promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned_v = ::libcc2rs::coroutine::OnDrop::new({
                    let v = v.clone();
                    move || {
                        {
                            let __p = (v).clone();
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
                            let __p = (__promise).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_19: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_8: Ptr<std_suspend_always> = temporary!(
                            __tmp_19 = Rc::new(RefCell::new({
                                Generator_std_basic_string_char___promise_type::initial_suspend(
                                    LvalueRef::bind((__promise).clone()),
                                )
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_8).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_8 = __awaiter_8.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_20: Value<std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_8).clone()),
                                                {
                                                    std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_8).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { ;
let __begin1 : Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(( *v.upgrade().deref()  ).begin() )) ;
;
;
let __end1 : Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(( *v.upgrade().deref()  ).end() )) ;
;
;
'loop_: for _ in Iterator::new( (__begin1 .as_pointer() ).bind_lvalue() , (__end1 .as_pointer() ).bind_lvalue_const() ) { let w : Ptr< Vec<i8> > = (Indirection::indirection((__begin1 .as_pointer() ).bind_lvalue_const())).as_pointer() ;
;
;
{ temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_21: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_9: Ptr< std_suspend_always >  = temporary!(__tmp_21 = Rc::new(RefCell::new(  { let __object = (__promise ).clone(); temporary!(__tmp_22 = Rc::new(RefCell::new({let mut r =  { ( *w.upgrade().deref()  ).clone() } ; r.pop(); (Ptr::<i8 >::from_string_literal(b"." ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} ))); Generator_std_basic_string_char___promise_type::yield_value ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_9 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_9 = __awaiter_9.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_23: Value<std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_9 ).clone()) ,   { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_9 ).clone()) , ) } ) } } ;
} } ::libcc2rs::throw({ let __p = Ptr::alloc(<std_runtime_error  as ZeroInitialization>::zero_init()); std_runtime_error::constructor_2(__p.clone(), Ptr::<i8 >::from_string_literal(b"out of words" ) ) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ]) ;
} ( { Generator_std_basic_string_char___promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Generator_std_basic_string_char___promise_type::unhandled_exception(
                                LvalueRef::bind((__promise).clone()),
                            )
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_24: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_10: Ptr<std_suspend_always> = temporary!(
                            __tmp_24 = Rc::new(RefCell::new({
                                Generator_std_basic_string_char___promise_type::final_suspend(
                                    LvalueRef::bind((__promise).clone()),
                                )
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_10).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_10 = __awaiter_10.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_25: Value<std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_10).clone()),
                                                {
                                                    std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(  { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_10).clone(),
                            ))
                        })
                    }
                };
            }
        }
    });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Scheduler {
    #[offset(0)]
    #[byte_size(40)]
    pub ready: std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
}
impl Scheduler {
    pub fn next(this: LvalueRef<Self>) -> A_35 {
        let this = this.as_pointer();
        return A_35 { s: (this).clone() };
    }
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !({
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::empty(
                LvalueRef::bind(field_ptr!(this, ready)),
            )
        }) {
            let h : Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(( *(  { std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::front_41 ( LvalueRef::bind(field_ptr!(this , ready) ) , ) }   ).as_pointer().upgrade().deref()  ).clone() )) ;
            {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::pop_front ( LvalueRef::bind(field_ptr!(this , ready) ) , )
            };
            {
                std_coroutine_handle_void_::resume(LvalueRef::bind(h.as_pointer()))
            };
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Scheduler>>) {
        let _a0 = _a0.const_cast();
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_7(field_ptr!(this, ready), LvalueRef::bind(field_ptr!(_a0 , ready) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, ready)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Scheduler>) {
        let _a0 = _a0.as_pointer();
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_9(field_ptr!(this, ready), RvalueRef::bind(field_ptr!(_a0 , ready) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, ready)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_1(field_ptr!(this, ready)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, ready)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct A_35 {
    #[offset(0)]
    #[byte_size(8)]
    pub s: Ptr<Scheduler>,
}
impl A_35 {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(h));
        {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::push_back_45 ( LvalueRef::bind(field_ptr!(field!(this , s).cloned() , ready) ) , LvalueRef ::bind ( h .as_pointer() ) , )
        };
    }
    pub fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Detached_promise_type {}
impl Detached_promise_type {
    pub fn get_return_object(this: LvalueRef<Self>) -> Detached {
        let this = this.as_pointer();
        return <Detached>::default();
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
        match ::libcc2rs::catch::<()>(&["St9exception"], || {
            ::libcc2rs::rethrow();
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                    let e: Ptr<std_exception> = (__thrown).clone();
                    printf!(b"unhandled %s\n", {
                        std_exception::what_virtual(LvalueRef::bind((e).clone()))
                    });
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Detached {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct ThrowsInSuspend {}
impl ThrowsInSuspend {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_logic_error as ZeroInitialization>::zero_init());
                std_logic_error::constructor_2(
                    __p.clone(),
                    Ptr::<i8>::from_string_literal(b"suspend"),
                );
                __p
            },
            "std::logic_error",
            [
                ("St11logic_error", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    pub fn await_resume(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return true;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Truth {
    #[offset(0)]
    pub b: bool,
}
impl Truth {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_pointer();
    }
    pub fn await_resume(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return field!(this, b).read();
    }
}
pub fn worker_36(s: LvalueRef<Scheduler>, mut id: i32, mut n: i32) -> Detached {
    let s = s.as_pointer();
    let __promise = Ptr::alloc(<Detached_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object =
        { Detached_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &s;
                let _ = &id;
                let _ = &n;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_26: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_11: Ptr<std_suspend_never> = temporary!(
                            __tmp_26 = Rc::new(RefCell::new({
                                Detached_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_11).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_11 = __awaiter_11.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_27: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_11).clone()),
                                                {
                                                    std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_11).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let left : Value<i32 > = Rc::new(RefCell::new(0_i32)) ;
let r : Value<i32 > = Rc::new(RefCell::new(0_i32)) ;
goto_block! ( { '__entry: { * left .borrow_mut() = n ;
;
;
} 'again: { { temporary!(__tmp_28: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_12: Ptr< A_35 >  = temporary!(__tmp_28 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_12 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_12 = __awaiter_12.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_29: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_12 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_12 ).clone()) , ) } ) } } ;
printf!( b"worker %d left %d\n" , id ,  *left.borrow()  ) ;
if   (*(*left.borrow_mut()) .prefix_dec()) > 0   { goto!('again) ;
} if { temporary!(__tmp_30: Value<Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_32: Value<Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { let __awaiter_13: Ptr< Truth >  = temporary!(__tmp_30 = Rc::new(RefCell::new(Truth { b : ( id == 1 ) , } ))) ;if !(  { Truth::await_ready ( LvalueRef::bind((__awaiter_13 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_13 = __awaiter_13.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_31: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Truth::await_suspend ( LvalueRef::bind((__awaiter_13 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Truth::await_resume ( LvalueRef::bind((__awaiter_13 ).clone()) , ) } ) } ) && ( ! ( { let __awaiter_14: Ptr< Truth >  = temporary!(__tmp_32 = Rc::new(RefCell::new(Truth { b : false , } ))) ;if !(  { Truth::await_ready ( LvalueRef::bind((__awaiter_14 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_14 = __awaiter_14.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_33: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Truth::await_suspend ( LvalueRef::bind((__awaiter_14 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Truth::await_resume ( LvalueRef::bind((__awaiter_14 ).clone()) , ) } ) } ) ) } { printf!( b"yes %d\n" , id ) ;
} 'loop_: while { temporary!(__tmp_34: Value<Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_15: Ptr< Truth >  = temporary!(__tmp_34 = Rc::new(RefCell::new(Truth { b : ( (*left.borrow_mut()) . postfix_inc () < 1 ) , } ))) ;if !(  { Truth::await_ready ( LvalueRef::bind((__awaiter_15 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_15 = __awaiter_15.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_35: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Truth::await_suspend ( LvalueRef::bind((__awaiter_15 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_35 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Truth::await_resume ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) } } { { temporary!(__tmp_36: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_16: Ptr< A_35 >  = temporary!(__tmp_36 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_16 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_16 = __awaiter_16.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_37: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_16 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_16 ).clone()) , ) } ) } } ;
} * r .borrow_mut() = if { temporary!(__tmp_38: Value<Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_17: Ptr< Truth >  = temporary!(__tmp_38 = Rc::new(RefCell::new(Truth { b : true , } ))) ;if !(  { Truth::await_ready ( LvalueRef::bind((__awaiter_17 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_17 = __awaiter_17.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_39: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Truth::await_suspend ( LvalueRef::bind((__awaiter_17 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Truth::await_resume ( LvalueRef::bind((__awaiter_17 ).clone()) , ) } ) } } { 5 } else { if { temporary!(__tmp_40: Value<Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_18: Ptr< Truth >  = temporary!(__tmp_40 = Rc::new(RefCell::new(Truth { b : false , } ))) ;if !(  { Truth::await_ready ( LvalueRef::bind((__awaiter_18 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_18 = __awaiter_18.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_41: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Truth::await_suspend ( LvalueRef::bind((__awaiter_18 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Truth::await_resume ( LvalueRef::bind((__awaiter_18 ).clone()) , ) } ) } } { 6 } else { 7 } } ;
;
;
printf!( b"%d r %d\n" , id ,  *r.borrow()  ) ;
match ::libcc2rs::coroutine::catch::<()>(&["St11logic_error", ], async {  { { temporary!(__tmp_42: Value<ThrowsInSuspend > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_19: Ptr< ThrowsInSuspend >  = temporary!(__tmp_42 = Rc::new(RefCell::new(<ThrowsInSuspend >::default() ))) ;if !(  { ThrowsInSuspend::await_ready ( LvalueRef::bind((__awaiter_19 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_19 = __awaiter_19.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_43: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { ThrowsInSuspend::await_suspend ( LvalueRef::bind((__awaiter_19 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { ThrowsInSuspend::await_resume ( LvalueRef::bind((__awaiter_19 ).clone()) , ) } ) } } ;
; ::libcc2rs::Flow::Next } }).await { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<Ptr< std_logic_error > >("St11logic_error") { let e : Ptr< std_logic_error > = (__thrown ).clone() ;
printf!( b"%s\n" ,   { std_logic_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }   ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
let mut __do_while = true ;
'loop_: while __do_while || ( true ) { __do_while = false ;
{ temporary!(__tmp_44: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_20: Ptr< A_35 >  = temporary!(__tmp_44 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_20 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_20 = __awaiter_20.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_45: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_20 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_20 ).clone()) , ) } ) } } ;
if   (*left.borrow()) > 3   { break ;
} (*left.borrow_mut()) . postfix_inc () ;
} switch! ( match id { __v if __v == 1  => { { temporary!(__tmp_46: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_21: Ptr< A_35 >  = temporary!(__tmp_46 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_21 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_21 = __awaiter_21.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_47: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_21 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_21 ).clone()) , ) } ) } } ;
;
;
}, __v if __v == 2  => { printf!( b"case 2 (%d)\n" , id ) ;
break ;
}, _ => {   { Detached_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) }   ;
return ::libcc2rs::Flow::Return ( () ) ;
;
}, } ) ;
{ temporary!(__tmp_49: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));::libcc2rs::throw({ let __p = Ptr::alloc(<std_runtime_error  as ZeroInitialization>::zero_init()); std_runtime_error::constructor_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_48 = Rc::new(RefCell::new({let mut __s = (Ptr::<i8 >::from_string_literal(b"end " ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_49 = Rc::new(RefCell::new(i32::format_into( id  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} ))) )) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ]) } ;
} } ) ;
} ( { Detached_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Detached_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_50: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_22: Ptr<std_suspend_never> = temporary!(
                            __tmp_50 = Rc::new(RefCell::new({
                                Detached_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_22).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_22 = __awaiter_22.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_51: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_22).clone()),
                                                {
                                                    std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_22).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct Opt_promise_type_Ret {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Opt_promise_type>,
    #[offset(8)]
    #[byte_size(8)]
    pub v: std_optional_int_,
}
impl Opt_promise_type_Ret {
    pub fn constructor_1(this: Ptr<Self>, p: LvalueRef<Opt_promise_type>) {
        let p = p.as_pointer();
        field!(this, p).write((p).clone());
        std_optional_int_::constructor_1(field_ptr!(this, v));
        field!(p, ret).write(field_ptr!(this, v));
    }
    pub fn to_std_optional_int_(this: LvalueRef<Self>) -> std_optional_int_ {
        let this = this.as_pointer();
        return field!(this, v).cloned();
    }
}
impl Destructible for Opt_promise_type_Ret {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Opt_promise_type {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<Opt>,
    #[offset(8)]
    #[byte_size(8)]
    pub ret: Ptr<std_optional_int_>,
}
impl Opt_promise_type {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<Opt_promise_type_Ret>) {
        let this = this.as_pointer();
        Opt_promise_type_Ret::constructor_1(__return.clone(), LvalueRef::bind((this).clone()));
        return;
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn return_value(this: LvalueRef<Self>, v: i32) {
        let this = this.as_pointer();
        let v: Value<i32> = Rc::new(RefCell::new(v));
        let __rhs = {
            let __v: Value<std_optional_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_int_::constructor_6_1(__v.as_pointer(), LvalueRef::bind(v.as_pointer()));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        field!(this, ret).cloned().write(__rhs);
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Opt_promise_type {
    fn default() -> Self {
        {
            Opt_promise_type {
                self_: Ptr::<Opt>::null(),
                ret: Ptr::<std_optional_int_>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Opt {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_optional_int_,
}
impl Opt {
    pub fn constructor_1(this: Ptr<Self>) {
        std_optional_int_::constructor_1(field_ptr!(this, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct OptAwait {
    #[offset(0)]
    #[byte_size(8)]
    pub o: std_optional_int_,
}
impl OptAwait {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return { std_optional_int_::has_value(LvalueRef::bind(field_ptr!(this, o))) };
    }
    pub fn await_suspend(this: LvalueRef<Self>, h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(h));
        {
            std_coroutine_handle_void_::destroy(LvalueRef::bind(h.as_pointer()))
        };
    }
    pub fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ std_optional_int_::operator_deref_25(LvalueRef::bind(field_ptr!(this, o))) })
            .as_pointer()
            .read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_optional_int_::constructor_1(field_ptr!(this, o));
    }
}
pub fn operator_co_await_37(mut o: std_optional_int_) -> OptAwait {
    return OptAwait { o: (o).clone() };
}
pub fn addopt_38(a: std_optional_int_, b: std_optional_int_) -> std_optional_int_ {
    let a: Value<std_optional_int_> = Rc::new(RefCell::new(a));
    let b: Value<std_optional_int_> = Rc::new(RefCell::new(b));
    let __promise = Ptr::alloc(<Opt_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    object!(__coro_gro, Opt_promise_type_Ret, |__coro_gro| ({
        Opt_promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __coro_gro.clone(),
        )
    }));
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
                    temporary!(__tmp_52: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_23: Ptr<std_suspend_never> = temporary!(
                            __tmp_52 = Rc::new(RefCell::new({
                                Opt_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_23).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_23 = __awaiter_23.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_53: Value<std_coroutine_handle_Opt_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_23).clone()),
                                                {
                                                    std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(  { std_coroutine_handle_Opt_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_23).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_54: Value<OptAwait > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_56: Value<OptAwait > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Opt_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) ,   { let __awaiter_24: Ptr< OptAwait >  = temporary!(__tmp_54 = Rc::new(RefCell::new(  { operator_co_await_37 ( { ( *a.borrow()  ).clone()  } , ) }   ))) ;if !(  { OptAwait::await_ready ( LvalueRef::bind((__awaiter_24 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_24 = __awaiter_24.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_55: Value<std_coroutine_handle_Opt_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { OptAwait::await_suspend ( LvalueRef::bind((__awaiter_24 ).clone()) ,   { std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(  { std_coroutine_handle_Opt_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { OptAwait::await_resume ( LvalueRef::bind((__awaiter_24 ).clone()) , ) } ) } + { let __awaiter_25: Ptr< OptAwait >  = temporary!(__tmp_56 = Rc::new(RefCell::new(  { operator_co_await_37 ( { ( *b.borrow()  ).clone()  } , ) }   ))) ;if !(  { OptAwait::await_ready ( LvalueRef::bind((__awaiter_25 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_25 = __awaiter_25.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_57: Value<std_coroutine_handle_Opt_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { OptAwait::await_suspend ( LvalueRef::bind((__awaiter_25 ).clone()) ,   { std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(  { std_coroutine_handle_Opt_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { OptAwait::await_resume ( LvalueRef::bind((__awaiter_25 ).clone()) , ) } ) }   , ) }   } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Opt_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_58: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_26: Ptr<std_suspend_never> = temporary!(
                            __tmp_58 = Rc::new(RefCell::new({
                                Opt_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_26).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_26 = __awaiter_26.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_59: Value<std_coroutine_handle_Opt_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_26).clone()),
                                                {
                                                    std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(  { std_coroutine_handle_Opt_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_26).clone()))
                        })
                    }
                };
            }
        }
    });
    return {
        Opt_promise_type_Ret::to_std_optional_int_(LvalueRef::bind(__coro_gro.as_pointer()))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_60: Value<Generator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<Generator_int_> =
            temporary!(__tmp_60, { iota_32(__tmp_60.as_pointer(), 1, 5,) });
        let __begin1: Value<Generator_int__iterator> = Rc::new(RefCell::new({
            Generator_int_::begin(LvalueRef::bind((__range1).clone()))
        }));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new({
            Generator_int_::end(LvalueRef::bind((__range1).clone()))
        }));
        'loop_: while !({
            Generator_int__iterator::operator_eq(LvalueRef::bind(__begin1.as_pointer()), {
                *__end1.borrow()
            })
        }) {
            'for_body: {
                let mut i: i32 = ({
                    Generator_int__iterator::operator_deref(LvalueRef::bind(__begin1.as_pointer()))
                })
                .const_cast()
                .read();
                printf!(b"%d ", i);
            }
            Generator_int__iterator::operator_inc(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    let a: Value<Node> = Rc::new(RefCell::new(Node {
        v: 1,
        l: Ptr::<Node>::null(),
        r: Ptr::<Node>::null(),
    }));
    let c: Value<Node> = Rc::new(RefCell::new(Node {
        v: 3,
        l: Ptr::<Node>::null(),
        r: Ptr::<Node>::null(),
    }));
    let b: Value<Node> = Rc::new(RefCell::new(Node {
        v: 2,
        l: (a.as_pointer()),
        r: (c.as_pointer()),
    }));
    {
        temporary!(__tmp_61: Value<Generator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<Generator_int_> = temporary!(__tmp_61, {
            walk_33(__tmp_61.as_pointer(), b.as_pointer())
        });
        let __begin1: Value<Generator_int__iterator> = Rc::new(RefCell::new({
            Generator_int_::begin(LvalueRef::bind((__range1).clone()))
        }));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new({
            Generator_int_::end(LvalueRef::bind((__range1).clone()))
        }));
        'loop_: while !({
            Generator_int__iterator::operator_eq(LvalueRef::bind(__begin1.as_pointer()), {
                *__end1.borrow()
            })
        }) {
            'for_body: {
                let mut i: i32 = ({
                    Generator_int__iterator::operator_deref(LvalueRef::bind(__begin1.as_pointer()))
                })
                .const_cast()
                .read();
                printf!(b"%d ", i);
            }
            Generator_int__iterator::operator_inc(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        {
            temporary!(__tmp_62: Value<Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range1: Ptr<
                Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            > = {
                temporary!(__tmp_65: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_64: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_63: Value<CxxVector<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_62, {
                    temporary!(
                        __tmp_63,
                        CxxVector::construct(
                            __tmp_63.as_pointer(),
                            ((temporary!(
                                __tmp_64 = Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_65 = Rc::new(RefCell::new(Box::<[_]>::from([
                                            {
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"x"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            },
                                            {
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"yy"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            },
                                        ])))
                                    )
                                    .decay(),
                                    2
                                )))
                            ))
                            .bind_parameter_object(),)
                        )
                    );
                    words_34(
                        __tmp_62.as_pointer(),
                        ParameterObject::bind(__tmp_63.as_pointer()),
                    )
                })
            };
            let __begin1: Value<Generator_std_basic_string_char___iterator> = Rc::new(
                RefCell::new({
                    Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind((__range1 ).clone()) , )
                }),
            );
            let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new({
                Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                    LvalueRef::bind((__range1).clone()),
                )
            }));
            'loop_: while !({
                Generator_std_basic_string_char___iterator::operator_eq(
                    LvalueRef::bind(__begin1.as_pointer()),
                    { *__end1.borrow() },
                )
            }) {
                'for_body: {
                    let w: Ptr<Vec<i8>> = ({
                        Generator_std_basic_string_char___iterator::operator_deref(LvalueRef::bind(
                            __begin1.as_pointer(),
                        ))
                    })
                    .const_cast();
                    {
                        let mut __bytes = (w.decay()).to_c_u8_bytes();
                        __bytes.push(b'\n');
                        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                            true => __bytes.len() as i32,
                            false => -1,
                        }
                    };
                }
                Generator_std_basic_string_char___iterator::operator_inc(LvalueRef::bind(
                    __begin1.as_pointer(),
                ));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                {
                    let mut __bytes =
                        ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) })
                            .to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(s, Scheduler::constructor_1());
    {
        worker_36(LvalueRef::bind(s.as_pointer()), 1, 2)
    };
    {
        worker_36(LvalueRef::bind(s.as_pointer()), 2, 3)
    };
    {
        worker_36(LvalueRef::bind(s.as_pointer()), 3, 1)
    };
    {
        Scheduler::run(LvalueRef::bind(s.as_pointer()))
    };
    let r: Value<std_optional_int_> = Rc::new(RefCell::new({
        temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            addopt_38(
                {
                    let __v: Value<std_optional_int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_optional_int_::constructor_6_2(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(__tmp_66 = Rc::new(RefCell::new(1)))),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<std_optional_int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_optional_int_::constructor_6_2(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(__tmp_67 = Rc::new(RefCell::new(2)))),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    }));
    {
        temporary!(__tmp_68: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({ std_optional_int_::has_value(LvalueRef::bind(r.as_pointer()),) }) as i32,
            {
                temporary!(__tmp_68 = Rc::new(RefCell::new(-1_i32)));
                std_optional_int_::value_or_34_int(
                    LvalueRef::bind(r.as_pointer()),
                    RvalueRef::bind(__tmp_68.as_pointer()),
                )
            }
        )
    };
    {
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            addopt_38(
                {
                    let __v: Value<std_optional_int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_optional_int_::constructor_6_2(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(__tmp_69 = Rc::new(RefCell::new(1)))),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<std_optional_int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_optional_int_::constructor_2(
                        __v.as_pointer(),
                        nullopt_23.with(|rc| *rc.borrow()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        };
        (*r.borrow_mut()) = __rhs
    };
    printf!(
        b"%d\n",
        ({ std_optional_int_::has_value(LvalueRef::bind(r.as_pointer()),) }) as i32
    );
    let g: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {
            let s: Ptr<Scheduler> = s.as_pointer();
        },
        |x: f64| -> Detached {
            let x: Value<f64> = Rc::new(RefCell::new(x));
            let __promise = Ptr::alloc(<Detached_promise_type>::default());
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
            let __object =
                { Detached_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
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
                            temporary!(__tmp_70: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_27: Ptr<std_suspend_never> = temporary!(
                                    __tmp_70 = Rc::new(RefCell::new({
                                        Detached_promise_type::initial_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    }))
                                );
                                if !({
                                    std_suspend_never::await_ready(LvalueRef::bind(
                                        (__awaiter_27).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_27 = __awaiter_27.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            {
                                                temporary!(__tmp_71: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                {
                                                    std_suspend_never::await_suspend(
                                                        LvalueRef::bind((__awaiter_27).clone()),
                                                        {
                                                            std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_71 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                                        (__awaiter_27).clone(),
                                    ))
                                })
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_72: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_28: Ptr< A_35 >  = temporary!(__tmp_72 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_28 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_28 = __awaiter_28.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_73: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_28 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_28 ).clone()) , ) } ) } } ;
printf!( b"generic %d %zu\n" ,   (*x.borrow()) as i32   , 0 ) ;
object!(__decomp_39,  std_tuple_double__int_  , |__decomp_39| { temporary!(__tmp_74: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_tuple_double__int_::constructor_3_1(__decomp_39.clone(), LvalueRef::bind(x .as_pointer() ), RvalueRef::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(2 ))) ))  }); ;
let p : Ptr< f64 > = (  { get_4 ( RvalueRef ::bind ( __decomp_39 .as_pointer() ) , ) }   ).as_pointer() ;
;
let q : Ptr< i32 > = (  { get_5 ( RvalueRef ::bind ( __decomp_39 .as_pointer() ) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_75: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_29: Ptr< A_35 >  = temporary!(__tmp_75 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_29 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_29 = __awaiter_29.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_76: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_29 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_76 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_29 ).clone()) , ) } ) } } ;
printf!( b"%d %d\n" ,   (p.read()) as i32   ,  q.read()  ) ;
} ( { Detached_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                                {
                                    Detached_promise_type::unhandled_exception(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                };
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_77: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_30: Ptr<std_suspend_never> = temporary!(
                                    __tmp_77 = Rc::new(RefCell::new({
                                        Detached_promise_type::final_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    }))
                                );
                                if !({
                                    std_suspend_never::await_ready(LvalueRef::bind(
                                        (__awaiter_30).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_30 = __awaiter_30.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            {
                                                temporary!(__tmp_78: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                {
                                                    std_suspend_never::await_suspend(
                                                        LvalueRef::bind((__awaiter_30).clone()),
                                                        {
                                                            std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_78 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                                        (__awaiter_30).clone(),
                                    ))
                                })
                            }
                        };
                    }
                }
            });
            __object
        },
        |x: i8, mut rest_1: i32, mut rest_2: i32| -> Detached {
            let x: Value<i8> = Rc::new(RefCell::new(x));
            let __promise = Ptr::alloc(<Detached_promise_type>::default());
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
            let __object =
                { Detached_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
            ::libcc2rs::coroutine::start(&__frame, {
                let __frame = __frame.clone();
                async move {
                    {
                        let _ = &x;
                        let _ = &rest_1;
                        let _ = &rest_2;
                        let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                            let __promise = __promise.clone();
                            move || {
                                __promise.delete();
                            }
                        });
                        {
                            temporary!(__tmp_79: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_31: Ptr<std_suspend_never> = temporary!(
                                    __tmp_79 = Rc::new(RefCell::new({
                                        Detached_promise_type::initial_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    }))
                                );
                                if !({
                                    std_suspend_never::await_ready(LvalueRef::bind(
                                        (__awaiter_31).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_31 = __awaiter_31.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            {
                                                temporary!(__tmp_80: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                {
                                                    std_suspend_never::await_suspend(
                                                        LvalueRef::bind((__awaiter_31).clone()),
                                                        {
                                                            std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_80 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                                        (__awaiter_31).clone(),
                                    ))
                                })
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_81: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_32: Ptr< A_35 >  = temporary!(__tmp_81 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_32 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_32 = __awaiter_32.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_82: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_32 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_82 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_32 ).clone()) , ) } ) } } ;
printf!( b"generic %d %zu\n" ,   (*x.borrow()) as i32   , 2 ) ;
object!(__decomp_40,  std_tuple_char__int_  , |__decomp_40| { temporary!(__tmp_83: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_tuple_char__int_::constructor_3_1(__decomp_40.clone(), LvalueRef::bind(x .as_pointer() ), RvalueRef::bind(temporary!(__tmp_83 = Rc::new(RefCell::new(2 ))) ))  }); ;
let p : Ptr< i8 > = (  { get_6 ( RvalueRef ::bind ( __decomp_40 .as_pointer() ) , ) }   ).as_pointer() ;
;
let q : Ptr< i32 > = (  { get_7 ( RvalueRef ::bind ( __decomp_40 .as_pointer() ) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_84: Value<A_35 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_33: Ptr< A_35 >  = temporary!(__tmp_84 = Rc::new(RefCell::new(  { Scheduler::next ( LvalueRef::bind((s ).clone()) , ) }   ))) ;if !(  { A_35::await_ready ( LvalueRef::bind((__awaiter_33 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_33 = __awaiter_33.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_85: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { A_35::await_suspend ( LvalueRef::bind((__awaiter_33 ).clone()) ,   { std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { A_35::await_resume ( LvalueRef::bind((__awaiter_33 ).clone()) , ) } ) } } ;
printf!( b"%d %d\n" ,   (p.read()) as i32   ,  q.read()  ) ;
} ( { Detached_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                                {
                                    Detached_promise_type::unhandled_exception(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                };
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_86: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_34: Ptr<std_suspend_never> = temporary!(
                                    __tmp_86 = Rc::new(RefCell::new({
                                        Detached_promise_type::final_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    }))
                                );
                                if !({
                                    std_suspend_never::await_ready(LvalueRef::bind(
                                        (__awaiter_34).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_34 = __awaiter_34.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            {
                                                temporary!(__tmp_87: Value<std_coroutine_handle_Detached_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                {
                                                    std_suspend_never::await_suspend(
                                                        LvalueRef::bind((__awaiter_34).clone()),
                                                        {
                                                            std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_87 = Rc::new(RefCell::new(  { std_coroutine_handle_Detached_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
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
                                        (__awaiter_34).clone(),
                                    ))
                                })
                            }
                        };
                    }
                }
            });
            __object
        }
    )));
    {
        (*g.borrow()).spec::<fn(f64) -> Detached>(0).call(1.5_f64)
    };
    {
        (*g.borrow())
            .spec::<fn(i8, i32, i32) -> Detached>(1)
            .call('a' as i8, 1, 2)
    };
    {
        Scheduler::run(LvalueRef::bind(s.as_pointer()))
    };
    0
}
pub fn current_new_handler_41() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_42.with(|v| v.as_pointer()));
}
pub fn get_new_handler_43() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_41() }).as_pointer().read();
}
thread_local!(
    static handler_42: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_44(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(32usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_45()
        };
    }
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_bad_alloc_45() {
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
pub fn throwing___throw_bad_array_new_length_46() {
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
pub fn checked_array_size_21(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_46()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_45()
        };
    }
    return n;
}
pub fn throwing_operator_New_47(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_43() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_45()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
impl CopyAssignable for std_tuple_char__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_char__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_double__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_double__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_double__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_double__int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = nullopt_23.with(|_| ());
    let _ = trivial__25.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_26.with(|_| ());
}
