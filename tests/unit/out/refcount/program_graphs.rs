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
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_3_ {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_2_> =
        Rc::new(RefCell::new(<std_in_place_index_t_2_>::default()));
);
thread_local!(
    pub static in_place_index_3: Value<std_in_place_index_t_3_> =
        Rc::new(RefCell::new(<std_in_place_index_t_3_>::default()));
);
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<f64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<f64>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<f64>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<f64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<f64>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true__
{
    type DifferenceType = i64;
    type ValueType = std_tuple_int__int__int_;
    type Pointer = Ptr<std_tuple_int__int__int_>;
    type Reference = LvalueRef<Const<std_tuple_int__int__int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn __invoke_4(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<Num>>,
) -> f64 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return {
            ({ ((*f.upgrade().deref()).__base).clone() }).call(LvalueRef::bind((args).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>>,
) -> f64 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return {
            ({ ((*f.upgrade().deref()).__base_3).clone() }).call(LvalueRef::bind((args).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>>,
) -> f64 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return {
            ({ ((*f.upgrade().deref()).__base_2).clone() }).call(LvalueRef::bind((args).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    args: LvalueRef<Const<Var>>,
) -> f64 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return {
            ({ ((*f.upgrade().deref()).__base_1).clone() }).call(LvalueRef::bind((args).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_Pt_ {}
impl std_equal_to_Pt_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Pt>>,
        b: LvalueRef<Const<Pt>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { Pt::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_std_pair_int__int__ {}
impl std_greater_std_pair_int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
        b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return LessThanComparable::is_less(
            ((b).clone()).bind_lvalue_const(),
            ((a).clone()).bind_lvalue_const(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt({
            StrongOrdering::from(
                (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_tuple_int__int__int__ {}
impl std_less_std_tuple_int__int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_tuple_int__int__int_>>,
        b: LvalueRef<Const<std_tuple_int__int__int_>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt({
            operator_cmp_8(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i32>>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<Const<i32>>,
    ) {
        let first = first.const_cast();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.const_cast();
        std___cpp2rust_tuple_elements_1__int__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest_2).clone()),
            LvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std___cpp2rust_tuple_elements_0__int__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__int__int_,
    #[offset(8)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<Const<i32>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_2__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_2__int_,
    #[offset(4)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int__int_ {}
impl std___cpp2rust_tuple_elements_2__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i32>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_2__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_2__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
thread_local!(
    pub static value_9: Value<usize> = Rc::new(RefCell::new(3));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_int__int__int__ {}
pub fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_13(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_14(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_15(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int__int__int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Const<i32>>,
        values_1: LvalueRef<i32>,
        values_2: LvalueRef<Const<i32>>,
    ) {
        let values_0 = values_0.const_cast();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.const_cast();
        std___cpp2rust_tuple_elements_0__int__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
            LvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__int__int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct std_tuple_int__int__int_ {
    #[offset(0)]
    #[byte_size(12)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int__int_,
}
pub fn get_16(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_13(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_17(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_18(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_19(t: RvalueRef<std_tuple_int__int__int_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_10(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_20(t: RvalueRef<std_tuple_int__int__int_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_11(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_21(t: RvalueRef<std_tuple_int__int__int_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_12(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn __cpp2rust_element_order_22(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.read()), &(b.read())));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_23(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_element_order_22(
                LvalueRef::bind(({ get_16(LvalueRef::bind((a).clone())) }).const_cast()),
                LvalueRef::bind(({ get_16(LvalueRef::bind((b).clone())) }).const_cast()),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        return {
            __cpp2rust_tuple_order_24(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_24(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_element_order_22(
                LvalueRef::bind(({ get_17(LvalueRef::bind((a).clone())) }).const_cast()),
                LvalueRef::bind(({ get_17(LvalueRef::bind((b).clone())) }).const_cast()),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        return {
            __cpp2rust_tuple_order_25(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_25(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_element_order_22(
                LvalueRef::bind(({ get_18(LvalueRef::bind((a).clone())) }).const_cast()),
                LvalueRef::bind(({ get_18(LvalueRef::bind((b).clone())) }).const_cast()),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        return {
            __cpp2rust_tuple_order_26(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_26(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return *libcc2rs::strong_ordering_equal().upgrade().deref();
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_8(
    a: LvalueRef<Const<std_tuple_int__int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        __cpp2rust_tuple_order_23(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_27(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Pt>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Pt__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_Pt__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_Pt__int__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_28(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    args: LvalueRef<Const<Pt>>,
) -> Ptr<std___cpp2rust_hash_node_Pt_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_Pt_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_Pt_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_29(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    args: RvalueRef<Pt>,
) -> Ptr<std___cpp2rust_hash_node_Pt_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_Pt_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_Pt_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_30(
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    args: RvalueRef<std_tuple_int__int__int_>,
) -> Ptr<std___cpp2rust_tree_node_std_tuple_int__int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_tuple_int__int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_tuple_int__int__int__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_31 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_32 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<f64>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_33(
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    args: LvalueRef<Const<std_tuple_int__int__int_>>,
) -> Ptr<std___cpp2rust_tree_node_std_tuple_int__int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_tuple_int__int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_tuple_int__int__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_34(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
    args: LvalueRef<(Value<Pt>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Pt__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_Pt__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_Pt__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_35(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
    args: RvalueRef<(Value<Pt>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Pt__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_Pt__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_Pt__int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_36(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    args: LvalueRef<Pt>,
) -> Ptr<std___cpp2rust_hash_node_Pt_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_Pt_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_Pt_::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_37(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_Pt__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_38(
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
    mut object: Ptr<std___cpp2rust_hash_node_Pt_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_39(
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_tuple_int__int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_40(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_41(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_42(
    __return: Ptr<CxxAllocator<std_tuple_int__int__int_>>,
    allocator: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_43(
    __return: Ptr<CxxAllocator<(Value<Pt>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_44(
    __return: Ptr<CxxAllocator<Pt>>,
    allocator: LvalueRef<Const<CxxAllocator<Pt>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_45(
    a: LvalueRef<Const<CxxAllocator<Pt>>>,
    b: LvalueRef<Const<CxxAllocator<Pt>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_46(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_47(
    a: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_48(
    a: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_49(
    a: LvalueRef<Const<CxxAllocator<Pt>>>,
    b: LvalueRef<Const<CxxAllocator<Pt>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_50(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_51(
    a: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_52(
    a: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_53(
    allocator: LvalueRef<CxxAllocator<Pt>>,
    other: LvalueRef<CxxAllocator<Pt>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_54(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_55(
    allocator: LvalueRef<CxxAllocator<std_tuple_int__int__int_>>,
    other: LvalueRef<CxxAllocator<std_tuple_int__int__int_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_56(
    allocator: LvalueRef<CxxAllocator<(Value<Pt>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Pt>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_57(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_58(
    allocator: LvalueRef<CxxAllocator<std_tuple_int__int__int_>>,
    other: LvalueRef<Const<CxxAllocator<std_tuple_int__int__int_>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_59(
    allocator: LvalueRef<CxxAllocator<(Value<Pt>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_60(
    allocator: LvalueRef<CxxAllocator<Pt>>,
    other: LvalueRef<Const<CxxAllocator<Pt>>>,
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
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return value as usize;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_Pt_ {}
impl std_hash_Pt_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, p: LvalueRef<Const<Pt>>) -> usize {
        let this = this.const_cast();
        let p = p.const_cast();
        return {
            temporary!(__tmp_0: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                std_hash_int_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new(<std_hash_int_>::default()))
                    )),
                    field!(p, x).read(),
                )
            })
            .wrapping_mul(31_usize))
            .wrapping_add({
                std_hash_int_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_1 = Rc::new(RefCell::new(<std_hash_int_>::default()))
                    )),
                    field!(p, y).read(),
                )
            })
        };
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
pub struct std___cpp2rust_key_of_set_Pt_ {}
impl std___cpp2rust_key_of_set_Pt_ {
    pub fn key(value: LvalueRef<Const<Pt>>) -> LvalueRef<Const<Pt>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_tuple_int__int__int__ {}
impl std___cpp2rust_key_of_set_std_tuple_int__int__int__ {
    pub fn key(
        value: LvalueRef<Const<std_tuple_int__int__int_>>,
    ) -> LvalueRef<Const<std_tuple_int__int__int_>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_Pt__int_ {}
impl std___cpp2rust_key_of_map_Pt__int_ {
    pub fn key(value: LvalueRef<Const<(Value<Pt>, Value<i32>)>>) -> LvalueRef<Const<Pt>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<f64>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<f64>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_40 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_Pt_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<Pt>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_Pt_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<Pt>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_hash_node_Pt_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<Pt>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__::constructor_3(RvalueRef::bind((other ).clone() )));
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_38(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ {
                __node_: Ptr::<std___cpp2rust_hash_node_Pt_>::null(),
                __allocator_: Ptr::<CxxAllocator<Pt>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_Pt__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Pt>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Pt>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Pt>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_37 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Pt>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_tuple_int__int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_tuple_int__int__int_>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_tuple_int__int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_tuple_int__int__int_>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_tuple_int__int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_tuple_int__int__int_> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_39 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_tuple_int__int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<std_tuple_int__int__int_>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_hash_iterator_Pt__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_Pt__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt___ { position : <std___cpp2rust_hash_iterator_Pt__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_Pt___Pt__std_allocator_Pt__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Pt__int____std_pair_const_Pt__int___std_allocator_std_pair_const_Pt__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_tuple_int__int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int____ { position : <std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_tuple_int__int__int____std_tuple_int__int__int___std_allocator_std_tuple_int__int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<f64>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<f64>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<std_tuple_int__int__int_>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<std_tuple_int__int__int_>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_tuple_int__int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(12)]
    pub value: std_tuple_int__int__int_,
}
pub fn __cpp2rust_tree_next_62(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_63(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_64(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_65(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_64((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_66(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_64((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_67(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_65((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_66((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_66((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_65((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<f64>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_62 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_62 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<f64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<f64>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<f64>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<f64>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base))) , value)   ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<f64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<f64>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_tuple_int__int__int_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_tuple_int__int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_tuple_int__int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_62(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_62(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    type DifferenceType = isize;
    type ValueType = std_tuple_int__int__int_;
    type Pointer = Ptr<std_tuple_int__int__int_>;
    type Reference = LvalueRef<Const<std_tuple_int__int__int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_eq_68(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_69(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_70(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<f64>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<f64>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_41 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_>, Value<bool>) > , value: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ , value: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn find_57 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_3 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_70 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___double_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_63 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_67 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_5: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_5,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_5.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<f64>) > , mut last : Ptr< (Value<Vec<i8>>, Value<f64>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___double_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<f64>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_57 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_50 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_54 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_tuple_int__int__int__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_tuple_int__int__int_>,
}
impl std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_tuple_int__int__int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_42 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>, Value<bool>) > , value: RvalueRef<std_tuple_int__int__int_ >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__new_77_class_std_tuple_int__int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__lower_bound_81_class_std_tuple_int__int__int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_tuple_int__int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_47 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_7 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_69 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) }   ) } { 'for_body: {   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__new_77_class_std_tuple_int__int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_tuple_int__int__int_ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_tuple_int__int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_tuple_int__int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_63 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_tuple_int__int__int__ > , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_67 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_tuple_int__int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ =   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_tuple_int__int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_tuple_int__int__int__ > , ) -> std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ { let this = this.as_pointer(); { return { temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_8,   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_tuple_int__int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_tuple_int__int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__new_77_const_class_std_tuple_int__int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_tuple_int__int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_tuple_int__int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_class_std_tuple_int__int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_tuple_int__int__int_ >, ) -> Ptr< std___cpp2rust_tree_node_std_tuple_int__int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_const_class_std_tuple_int__int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> Ptr< std___cpp2rust_tree_node_std_tuple_int__int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_tuple_int__int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int__int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_tuple_int__int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_58 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_55 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___double__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___double__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn at_7 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<Const<f64 >> { let this = this.const_cast(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::find_57 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_9 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::end_22 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ))); operator_eq_68 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_9.as_pointer() ) , ) }   } {   { throwing___throw_out_of_range_71 ( Ptr::<i8 >::from_string_literal(b"map::at" ) , ) }   ;
} return LvalueRef ::bind ( (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___true_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<f64>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Add_ {}
impl std_default_delete_Add_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Add>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(80usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Mul_ {}
impl std_default_delete_Mul_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Mul>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(80usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Mul>,
        _a1: LvalueRef<std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_>,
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
pub struct std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Mul>,
}
impl std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Mul>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Mul>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Mul_> =
            Rc::new(RefCell::new(<std_default_delete_Mul_>::default()));
        std_default_delete_Mul_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Mul>) {
        let this = this.as_pointer();
        let mut old: Ptr<Mul> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_Mul_ptr_struct_std_default_delete_struct_Mul__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Mul>,
        _a1: LvalueRef<std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_ {
                pointer_: Ptr::<Mul>::null(),
            }
        }
    }
}
impl std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Add>,
        _a1: LvalueRef<std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_>,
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
pub struct std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Add>,
}
impl std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Add>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Add>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Add_> =
            Rc::new(RefCell::new(<std_default_delete_Add_>::default()));
        std_default_delete_Add_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Add>) {
        let this = this.as_pointer();
        let mut old: Ptr<Add> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_Add_ptr_struct_std_default_delete_struct_Add__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Add>,
        _a1: LvalueRef<std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_ {
                pointer_: Ptr::<Add>::null(),
            }
        }
    }
}
impl std_unique_ptr_Add__std_default_delete_Add__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_>::default());
    }
}
impl std_unique_ptr_Add__std_default_delete_Add__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<Add>) {
        std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::constructor_2(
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
pub struct std_unique_ptr_Add__std_default_delete_Add__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_,
}
impl std_unique_ptr_Add__std_default_delete_Add__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Add__std_default_delete_Add__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Add> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Add> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Add> {
        let this = this.as_pointer();
        let mut p: Ptr<Add> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Add>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Add__std_default_delete_Add__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Add>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Add__std_default_delete_Add__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__>,
    ) -> LvalueRef<std_unique_ptr_Add__std_default_delete_Add__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Add_ptr__std_default_delete_Add___true_::__assign_8_struct_Add_ptr_struct_std_default_delete_struct_Add__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Add__std_default_delete_Add__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_Mul__std_default_delete_Mul__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_>::default());
    }
}
impl std_unique_ptr_Mul__std_default_delete_Mul__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<Mul>) {
        std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::constructor_2(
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
pub struct std_unique_ptr_Mul__std_default_delete_Mul__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_,
}
impl std_unique_ptr_Mul__std_default_delete_Mul__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Mul__std_default_delete_Mul__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Mul> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Mul> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Mul> {
        let this = this.as_pointer();
        let mut p: Ptr<Mul> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Mul>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Mul__std_default_delete_Mul__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Mul>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Mul__std_default_delete_Mul__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
    ) -> LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Mul_ptr__std_default_delete_Mul___true_::__assign_8_struct_Mul_ptr_struct_std_default_delete_struct_Mul__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Mul__std_default_delete_Mul__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_72(
    __return: Ptr<std_unique_ptr_Add__std_default_delete_Add__>,
    args: RvalueRef<Add>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Add__std_default_delete_Add__::constructor_3_2(__return.clone(), {
        let __p = Ptr::alloc(<Add as ZeroInitialization>::zero_init());
        Add::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    });
    return;
}
pub fn make_unique_73(
    __return: Ptr<std_unique_ptr_Mul__std_default_delete_Mul__>,
    args: RvalueRef<Mul>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Mul__std_default_delete_Mul__::constructor_3_2(__return.clone(), {
        let __p = Ptr::alloc(<Mul as ZeroInitialization>::zero_init());
        Mul::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___
{
    #[offset(0)]
    #[byte_size(24)]
    c: CxxVector<(Value<i32>, Value<i32>)>,
    #[offset(24)]
    #[byte_size(1)]
    comp: std_greater_std_pair_int__int__,
}
impl std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { CxxVector::construct( field_ptr!(this, c) , ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); field!(this, comp).write(<std_greater_std_pair_int__int__ >::default() ); } pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ((*this .upgrade().deref()) . c ).empty() ;
} pub fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(Value<i32>, Value<i32>) >> { let this = this.const_cast(); return LvalueRef ::bind (  { ((*this .upgrade().deref()) . c ).front() }  ) ;
} pub fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); CxxVector::push_back((field_ptr!(this , c) ).bind_lvalue(), ((value ).clone()).bind_rvalue()) ;
{ temporary!(__tmp_10: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_10 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_11 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); push_heap_74 ( ParameterObject::bind(__tmp_10.as_pointer()) , ParameterObject::bind(__tmp_11.as_pointer()) , field!(this , comp).read() , ) }   } ;
} pub fn pop ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { temporary!(__tmp_12: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_13: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_12 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_13 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); pop_heap_75 ( ParameterObject::bind(__tmp_12.as_pointer()) , ParameterObject::bind(__tmp_13.as_pointer()) , field!(this , comp).read() , ) }   } ;
CxxVector::pop_back((field_ptr!(this , c) ).bind_lvalue()) ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct( field_ptr!(this, c) , ((field_ptr!(_a0 , c) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); field!(this, comp).write({ (*_a0.upgrade().deref()) . comp  } ); } pub fn emplace_19_int_ref_int_ref ( this: LvalueRef<Self> , args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, ) { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); CxxVector::emplace_back((field_ptr!(this , c) ).bind_lvalue(), (<LvalueRef<i32 >>::bind((args_0 ).clone() ),<LvalueRef<i32 >>::bind((args_1 ).clone() ),)) ;
{ temporary!(__tmp_14: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_14 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_15 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); push_heap_74 ( ParameterObject::bind(__tmp_14.as_pointer()) , ParameterObject::bind(__tmp_15.as_pointer()) , field!(this , comp).read() , ) }   } ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_ , }
impl std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_Pt_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Pt>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(*args.upgrade().deref());
    }
}
impl std___cpp2rust_hash_node_Pt_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<Pt>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(*args.upgrade().deref());
    }
}
impl std___cpp2rust_hash_node_Pt_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Pt>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(*args.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_Pt_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: Pt,
}
impl std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<Pt>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Pt>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<Pt>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(*key.upgrade().deref());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_hash_node_std_pair_const_Pt__int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(12)]
    pub value: (Value<Pt>, Value<i32>),
}
pub fn __cpp2rust_next_bucket_count_76(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_77.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_78.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_78.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_Pt__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_Pt__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pt>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_hash_node_Pt_>(offset_of_field!(
                    std___cpp2rust_hash_node_Pt_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_Pt__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_Pt__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_Pt__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_Pt__true_ {
    type DifferenceType = isize;
    type ValueType = Pt;
    type Pointer = Ptr<Pt>;
    type Reference = LvalueRef<Const<Pt>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_Pt__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_Pt__true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Pt>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Pt>, Value<i32>);
    type Pointer = Ptr<(Value<Pt>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Pt>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_Pt__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Pt__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Pt>, Value<i32>);
    type Pointer = Ptr<(Value<Pt>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Pt>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_79(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_Pt__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_Pt__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_80(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_Pt__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_Pt__true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_Pt__true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_Pt__true_ {
    type DifferenceType = isize;
    type ValueType = Pt;
    type Pointer = Ptr<Pt>;
    type Reference = LvalueRef<Const<Pt>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_Pt__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_Pt__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_Pt__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Pt>, Value<i32>);
    type Pointer = Ptr<(Value<Pt>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Pt>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_Pt__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_Pt__int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_Pt__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_Pt__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Pt>, Value<i32>);
    type Pointer = Ptr<(Value<Pt>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Pt>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_Pt_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_Pt_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Pt>,
}
impl std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_Pt_ >>, equal: LvalueRef<Const<std_equal_to_Pt_ >>, allocator: LvalueRef<Const<CxxAllocator<Pt> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Pt> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_Pt_ >>, equal: LvalueRef<Const<std_equal_to_Pt_ >>, allocator: LvalueRef<Const<CxxAllocator<Pt> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__insert_all_86_const_struct_Pt_ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_44 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_Pt__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_Pt__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_Pt__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_Pt__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_Pt__true_>, Value<bool>) > , value: LvalueRef<Const<Pt >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_Pt_ > =   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__find_97_struct_Pt ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_Pt__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__new_83_const_struct_Pt_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__count_96_struct_Pt ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_Pt_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_38 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_Pt__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_16: Value<std___cpp2rust_hash_iterator_Pt__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_16 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_79 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) }   ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_Pt__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__new_83_struct_Pt ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_Pt__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_Pt__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Pt >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_Pt_>(offset_of_field!(std___cpp2rust_hash_node_Pt_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_Pt_>(offset_of_field!(std___cpp2rust_hash_node_Pt_, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_76 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_Pt_ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_Pt__true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_Pt__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_Pt__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_Pt_ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_Pt_ > =   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__find_97_struct_Pt ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pt_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_Pt__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_Pt__true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_81 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_Pt_>(offset_of_field!(std___cpp2rust_hash_node_Pt_, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_Pt_ > =   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__new_83_struct_Pt_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_Pt_>(offset_of_field!(std___cpp2rust_hash_node_Pt_, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_Pt_>(offset_of_field!(std___cpp2rust_hash_node_Pt_, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_83_const_struct_Pt_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Pt >>, ) -> Ptr< std___cpp2rust_hash_node_Pt_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_Pt ( this: LvalueRef<Const<Self>> , args: RvalueRef<Pt >, ) -> Ptr< std___cpp2rust_hash_node_Pt_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_Pt_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Pt >, ) -> Ptr< std___cpp2rust_hash_node_Pt_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_86_const_struct_Pt_ptr ( this: LvalueRef<Self> , mut first : Ptr< Pt > , mut last : Ptr< Pt > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_Pt__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_96_struct_Pt ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__find_97_struct_Pt ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_97_struct_Pt ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_Pt_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_Pt_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_Pt_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_Pt_>(offset_of_field!(std___cpp2rust_hash_node_Pt_, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_Pt_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_60 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_49 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_Pt_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_Pt_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Pt>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_Pt_ >>, equal: LvalueRef<Const<std_equal_to_Pt_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<Pt>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_43 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_48 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_17: Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_17 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_80 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_17.as_pointer() ) , ) }   ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__new_83_struct_std_pair_const_struct_Pt__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Pt >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Pt__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_76 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Pt__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > =   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__find_97_struct_Pt ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Pt__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_81 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > =   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__new_83_struct_std_pair_const_struct_Pt__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_83_struct_std___cpp2rust_mapped_struct_Pt ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Pt >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_83_struct_std_pair_const_struct_Pt__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<Pt>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std_pair_const_struct_Pt__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Pt>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_97_struct_Pt ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pt >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Pt__int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_Pt__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_59 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_56 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_77: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_78: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ])));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_ , }
impl std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_18: Value<std_hash_Pt_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_19: Value<std_equal_to_Pt_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_20: Value<CxxAllocator<(Value<Pt>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(<std_hash_Pt_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(<std_equal_to_Pt_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Pt >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize =   { std_hash_Pt_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Pt__int__ > =   { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__find_97_struct_Pt ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ( node ).is_null() { { temporary!(__tmp_21: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node =   { temporary!(__tmp_21 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__new_83_struct_std___cpp2rust_mapped_struct_Pt ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_21.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   } ;
  { std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }   ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_ , }
impl std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            temporary!(__tmp_22: Value<std_hash_Pt_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<std_equal_to_Pt_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<CxxAllocator<Pt> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(<std_hash_Pt_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(<std_equal_to_Pt_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<Pt>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_Pt_>>,
        __a3: LvalueRef<Const<std_equal_to_Pt_>>,
        __a4: LvalueRef<Const<CxxAllocator<Pt>>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a2 = __a2.const_cast();
        let __a3 = __a3.const_cast();
        let __a4 = __a4.const_cast();
        std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
pub fn __cpp2rust_construct_82(object: LvalueRef<Num>, args: RvalueRef<Num>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_83((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_84(object: LvalueRef<Var>, args: RvalueRef<Var>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_85((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_86(
    object: LvalueRef<std_unique_ptr_Add__std_default_delete_Add__>,
    args: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_87((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_88(
    object: LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
    args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_89((object).clone(), RvalueRef::bind((args).clone()))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_variant_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_variant_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                    std_bad_variant_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_variant_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_variant_access {
    fn delete_virtual(__p: Ptr<std_bad_variant_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::get: wrong index for variant");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_variant_access>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_variant_access>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
thread_local!(
    pub static variant_npos_90: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_1(this: Ptr<Self>, ) { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_2_1(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_4_2(this: Ptr<Self>, value: LvalueRef<Const<Num >>, ) { let value = value.const_cast(); std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_2_2(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((value ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_4_3(this: Ptr<Self>, value: LvalueRef<Const<Var >>, ) { let value = value.const_cast(); std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_2_3(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) , LvalueRef::bind((value ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_4_4(this: Ptr<Self>, value: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) { let value = value.as_pointer(); std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_2_4(field_ptr!(this, __base), in_place_index_2 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_4_5(this: Ptr<Self>, value: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) { let value = value.as_pointer(); std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_2_5(field_ptr!(this, __base), in_place_index_3 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_4_6(this: Ptr<Self>, value: RvalueRef<Num >, ) { let value = value.as_pointer(); std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_2_6(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_4_7(this: Ptr<Self>, value: RvalueRef<Var >, ) { let value = value.as_pointer(); std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_2_7(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
thread_local!(
    static __trivial_91: Value<bool> =
        Rc::new(RefCell::new((true) && ((false) && ((false) && (false)))));
);
thread_local!(
    static __copies_96: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((false) && (false)))));
);
thread_local!(
    static __moves_101: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __copy_assigns_106: Value<bool> = Rc::new(RefCell::new(
        (false) && ((true) && ((true) && ((false) && (false)))),
    ));
);
thread_local!(
    static __move_assigns_111: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && (true)))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { #[offset(0)] #[byte_size(40)] pub __base : std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let other = other.as_pointer(); std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } });   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_21_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub fn valueless_by_exception ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   ( field!(field!(this , __base), __index).read() as i32 ) == ( ( (18446744073709551615 as usize ) as u8 ) as i32 )   ;
} pub fn index ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return if   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::valueless_by_exception ( LvalueRef::bind(this.clone()) , ) }   {  18446744073709551615 as usize   } else {   field!(field!(this , __base), __index).read() as usize   } ;
} fn __construct_19_0_struct_Num ( this: LvalueRef<Self> , args: RvalueRef<Num >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_82 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_116 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   0_u64 as u8   ) ;
} fn __construct_19_1_struct_Var ( this: LvalueRef<Self> , args: RvalueRef<Var >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_84 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_117 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   1_u64 as u8   ) ;
} fn __construct_19_2_class_std_unique_ptr_struct_Add_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_86 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_118 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   2_u64 as u8   ) ;
} fn __construct_19_3_class_std_unique_ptr_struct_Mul_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_88 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_119 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   3_u64 as u8   ) ;
} fn __move_21_0 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( { (*other.upgrade().deref()) . __base . __index  } as u64 ) == 0_u64   {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__construct_19_0_struct_Num ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_116 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_21_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __move_21_1 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( { (*other.upgrade().deref()) . __base . __index  } as u64 ) == 1_u64   {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__construct_19_1_struct_Var ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_117 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_21_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __move_21_2 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( { (*other.upgrade().deref()) . __base . __index  } as u64 ) == 2_u64   {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__construct_19_2_class_std_unique_ptr_struct_Add_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_118 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_21_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __move_21_3 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( { (*other.upgrade().deref()) . __base . __index  } as u64 ) == 3_u64   {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__construct_19_3_class_std_unique_ptr_struct_Mul_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_119 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_21_4 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __move_21_4 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { } } fn __assign_moved_24_0 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( field!(field!(this , __base), __index).read() as u64 ) == 0_u64   { let __rhs =  *(  { __cpp2rust_alternative_116 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer().upgrade().deref()  ;
(  { __cpp2rust_alternative_116 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() .write( __rhs ) ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_24_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __assign_moved_24_1 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( field!(field!(this , __base), __index).read() as u64 ) == 1_u64   {   { let _arg0: Ptr< Var >  = (  { __cpp2rust_alternative_117 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ; assign!(*(  { __cpp2rust_alternative_117 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer()  = RvalueRef(*_arg0)) }   ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_24_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __assign_moved_24_2 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( field!(field!(this , __base), __index).read() as u64 ) == 2_u64   {   { let _other: Ptr< std_unique_ptr_Add__std_default_delete_Add__ >  = (  { __cpp2rust_alternative_118 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ; assign!(*(  { __cpp2rust_alternative_118 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer()  = RvalueRef(*_other)) }   ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_24_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __assign_moved_24_3 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { if   ( field!(field!(this , __base), __index).read() as u64 ) == 3_u64   {   { let _other: Ptr< std_unique_ptr_Mul__std_default_delete_Mul__ >  = (  { __cpp2rust_alternative_119 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ; assign!(*(  { __cpp2rust_alternative_119 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer()  = RvalueRef(*_other)) }   ;
} else {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_24_4 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } } fn __assign_moved_24_4 ( this: LvalueRef<Self> , other: LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); { } } }
impl MoveAssignable for std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >, ) -> LvalueRef<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); let other = other.as_pointer(); if  {   field!(field!(this , __base), __index).read() as i32    } == { ( { (*other.upgrade().deref()) . __base . __index  } as i32 )  }  {   { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__assign_moved_24_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else {   { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__move_21_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    pub static variant_size_v_120: Value<usize> = Rc::new(RefCell::new((4 as u64) as usize));
);
pub fn __cpp2rust_index_among_122() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_123() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_124() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_124() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_125() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_126() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_126() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_127() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_127() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_128() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_129() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_129() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_130() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_130() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_131() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_131() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_95: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_94: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_93: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_92: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: LvalueRef<Const<Num >>, ) { let args = args.const_cast(); this.write({ let __u: Value<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(__u.as_pointer()).write(  *args.upgrade().deref()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_2(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<Num >, ) { let args = args.as_pointer(); this.write({ let __u: Value<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(__u.as_pointer()).write(  *args.upgrade().deref()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_3(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(__u.as_pointer()).write( <Num >::default() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_4(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: LvalueRef<Const<Var >>, ) { let args = args.const_cast(); this.write(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(this.clone()), in_place_index_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_5(this: Ptr<Self>, mut _a0 : std_in_place_index_t_2_ , args: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_2(std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(this.clone()), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_6(this: Ptr<Self>, mut _a0 : std_in_place_index_t_3_ , args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_3(std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(this.clone()), in_place_index_2 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_7(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<Var >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_4(std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(this.clone()), in_place_index_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { #[offset(0)] #[byte_size(32)] #[array_len(32)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(32)] pub rest : std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<Num > { this.reinterpret_cast() } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > { field_ptr!(this, rest) } }
impl std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write({ let __u: Value<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::none(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl Destructible for std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); } }
impl std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: LvalueRef<Const<Var >>, ) { let args = args.const_cast(); this.write({ let __u: Value<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(__u.as_pointer()).write( ( *args.upgrade().deref()  ).clone() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_4(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<Var >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); Var::constructor_3(std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(this.clone()), RvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_2(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(this.clone()), in_place_index_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_3(this: Ptr<Self>, mut _a0 : std_in_place_index_t_2_ , args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_2(std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(this.clone()), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { #[offset(0)] #[byte_size(32)] #[array_len(32)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(32)] pub first : Var , #[object] #[offset(0)] #[byte_size(8)] pub rest : std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , #[object] __active: ::libcc2rs::ActiveMember, }
impl std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<Var > { this.set_active_member(|u| &u.__active, 1); field_ptr!(this, first) } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > { this.set_active_member(|u| &u.__active, 2); field_ptr!(this, rest) } }
impl std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl Destructible for std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); } }
impl std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std_unique_ptr_Add__std_default_delete_Add__::constructor_6(std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(this.clone()), RvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn construct_2(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(this.clone()), in_place_index_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___
{
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: std_unique_ptr_Add__std_default_delete_Add__,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<std_unique_ptr_Add__std_default_delete_Add__ > { this.set_active_member(|u| &u.__active, 1); field_ptr!(this, first) } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___ > { this.set_active_member(|u| &u.__active, 2); field_ptr!(this, rest) } }
impl std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl Destructible for std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); } }
impl std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___ as ZeroInitialization>::zero_init());
        std_unique_ptr_Mul__std_default_delete_Mul__::constructor_6(
            std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___::first(
                this.clone(),
            ),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: std_unique_ptr_Mul__std_default_delete_Mul__,
}
impl std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_unique_ptr_Mul__std_default_delete_Mul__> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___ {}
impl Destructible for std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
pub fn __cpp2rust_alternative_152(
    all: LvalueRef<Const<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_153 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_153(
    all: LvalueRef<Const<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_154 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_154(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_155 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_155(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___>,
    >,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_156(
    all: LvalueRef<Const<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_157 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_157(
    all: LvalueRef<Const<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_158 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_158(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_159(
    all: LvalueRef<Const<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<Var>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_160 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_160(
    all: LvalueRef<Const<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<Var>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_161(
    all: LvalueRef<Const<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<Num>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_116(
    all: LvalueRef<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<Num> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_117(
    all: LvalueRef<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<Var> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_162 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_162(
    all: LvalueRef<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<Var> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_118(
    all: LvalueRef<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<std_unique_ptr_Add__std_default_delete_Add__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_163 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_163(
    all: LvalueRef<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<std_unique_ptr_Add__std_default_delete_Add__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_164 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_164(
    all: LvalueRef<std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<std_unique_ptr_Add__std_default_delete_Add__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_119(
    all: LvalueRef<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_165 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_165(
    all: LvalueRef<std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_166 ( LvalueRef ::bind ( (std___cpp2rust_union_false__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_166(
    all: LvalueRef<std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_167 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_167(
    all: LvalueRef<std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___>,
) -> LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_unique_ptr_Mul__std_default_delete_Mul___::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_2_2(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , args: LvalueRef<Const<Num >>, ) { let args = args.const_cast(); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(field_ptr!(this, __all), index , LvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  0_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_2_3(this: Ptr<Self>, mut index: std_in_place_index_t_1_ , args: LvalueRef<Const<Var >>, ) { let args = args.const_cast(); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_4(field_ptr!(this, __all), index , LvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  1_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_2_4(this: Ptr<Self>, mut index: std_in_place_index_t_2_ , args: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) { let args = args.as_pointer(); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_5(field_ptr!(this, __all), index , RvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  2_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_2_5(this: Ptr<Self>, mut index: std_in_place_index_t_3_ , args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) { let args = args.as_pointer(); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_6(field_ptr!(this, __all), index , RvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  3_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_2_6(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , args: RvalueRef<Num >, ) { let args = args.as_pointer(); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_2(field_ptr!(this, __all), index , RvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  0_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_2_7(this: Ptr<Self>, mut index: std_in_place_index_t_1_ , args: RvalueRef<Var >, ) { let args = args.as_pointer(); std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_7(field_ptr!(this, __all), index , RvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  1_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_3(field_ptr!(this, __all), index ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { #[offset(0)] #[byte_size(32)] pub __all : std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , #[offset(32)] pub __index : u8 , }
impl std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_1(field_ptr!(this, __all)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  (18446744073709551615 as usize ) as u8   ); } pub fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_7_0 ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn __destroy_7_0 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 0_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
_ = (  { __cpp2rust_alternative_116 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ;
} else {   { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_7_1 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_1 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 1_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue((  { __cpp2rust_alternative_117 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() )) ;
} else {   { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_7_2 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_2 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 2_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
  { <std_unique_ptr_Add__std_default_delete_Add__ as Destructible>::destroy ( LvalueRef::bind((  { __cpp2rust_alternative_118 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_7_3 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_3 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 3_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
  { <std_unique_ptr_Mul__std_default_delete_Mul__ as Destructible>::destroy ( LvalueRef::bind((  { __cpp2rust_alternative_119 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__destroy_7_4 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_4 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { } } }
impl Destructible for std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_variant_storage_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
} }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
impl std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ { }
pub fn get_168(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<Num>> {
    let v = v.const_cast();
    if ({
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
    }) != (0_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_169()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_161(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_170(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let v = v.const_cast();
    if ({
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
    }) != (3_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_169()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_152(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_171(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>> {
    let v = v.const_cast();
    if ({
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
    }) != (2_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_169()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_156(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_172(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<Var>> {
    let v = v.const_cast();
    if ({
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
    }) != (1_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_169()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_159(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_173(
    v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>> {
    let v = v.const_cast();
    return LvalueRef::bind(({ get_170(LvalueRef::bind((v).clone())) }).const_cast());
}
pub fn get_if_174(
    mut v : Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> Ptr<Num> {
    return if (!((v).is_null()))
        && (({
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
        }) == (0_u64 as usize))
    {
        ({ __cpp2rust_alternative_161(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast()
    } else {
        Ptr::<Num>::null()
    };
}
pub fn get_if_175(
    mut v : Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> Ptr<Var> {
    return if (!((v).is_null()))
        && (({
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
        }) == (1_u64 as usize))
    {
        ({ __cpp2rust_alternative_159(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast()
    } else {
        Ptr::<Var>::null()
    };
}
pub fn get_if_176(
    mut v : Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> Ptr<std_unique_ptr_Add__std_default_delete_Add__> {
    return if (!((v).is_null()))
        && (({
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
        }) == (2_u64 as usize))
    {
        ({ __cpp2rust_alternative_156(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast()
    } else {
        Ptr::<std_unique_ptr_Add__std_default_delete_Add__>::null()
    };
}
pub fn get_if_177(
    mut v : Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> Ptr<Num> {
    return { get_if_174(v) };
}
pub fn get_if_178(
    mut v : Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> Ptr<Var> {
    return { get_if_175(v) };
}
pub fn get_if_179(
    mut v : Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> Ptr<std_unique_ptr_Add__std_default_delete_Add__> {
    return { get_if_176(v) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_double__1_ {}
impl std___cpp2rust_visitor_double__1_ {
    pub fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.const_cast();
        return {
            std___cpp2rust_visitor_double__1_::visit_from_2_0_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
    }
    pub fn visit_from_2_0_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
            }) != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_double__1_::visit_from_2_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Num_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_168 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        };
    }
    pub fn visit_from_2_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
            }) != (1_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_double__1_::visit_from_2_2_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Var_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_172 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        };
    }
    pub fn visit_from_2_2_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((v ).clone()) , )
            }) != (2_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_double__1_::visit_from_2_3_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Add__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_171 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        };
    }
    pub fn visit_from_2_3_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        v: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    ) -> f64 {
        let f = f.as_pointer();
        let v = v.const_cast();
        {}
        return {
            std___cpp2rust_visitor_double__0_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Mul__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_170 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_double__0_ {}
impl std___cpp2rust_visitor_double__0_ {
    pub fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Mul__ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>>,
    ) -> f64 {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            return {
                __invoke_5(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_unique_ptr_struct_Add__ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>>,
    ) -> f64 {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            return {
                __invoke_6(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Var_ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<Var>>,
    ) -> f64 {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            return {
                __invoke_7(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_struct_Num_ref(
        f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
        args: LvalueRef<Const<Num>>,
    ) -> f64 {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            return {
                __invoke_4(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn visit_180(
    f: RvalueRef<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ >,
    variants: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) -> f64 {
    let f = f.as_pointer();
    let variants = variants.const_cast();
    if ({
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::valueless_by_exception ( LvalueRef::bind((variants ).clone()) , )
    }) || (false)
    {
        {
            throwing___throw_bad_variant_access_169()
        };
    }
    return {
        std___cpp2rust_visitor_double__1_::visit_1_struct_overloaded_class__lambda_at_program_graphs_cpp_101_32___class__lambda_at_program_graphs_cpp_102_32___class__lambda_at_program_graphs_cpp_103_32___class__lambda_at_program_graphs_cpp_106_32___const_class_std_variant_struct_Num__struct_Var__class_std_unique_ptr_struct_Add___class_std_unique_ptr_struct_Mul____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Graph_int__Edge {
    #[offset(0)]
    pub to: i32,
    #[offset(4)]
    pub w: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Graph_int_ {
    #[offset(0)]
    #[byte_size(24)]
    adj_: CxxVector<CxxVector<Graph_int__Edge>>,
}
impl Graph_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        {
            temporary!(__tmp_25: Value<CxxAllocator<CxxVector<Graph_int__Edge>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_25 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_181(
                    field_ptr!(this, adj_),
                    n as usize,
                    LvalueRef::bind(__tmp_25.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, adj_)));
            }
        });
    }
    pub fn add(this: LvalueRef<Self>, mut a: i32, mut b: i32, mut w: i32) {
        let this = this.as_pointer();
        CxxVector::push_back(
            ({ ((*this.upgrade().deref()).adj_).element(a as usize) }).bind_lvalue(),
            Graph_int__Edge { to: b, w: w },
        );
        CxxVector::emplace_back(
            (({ throwing_vector_at_182(LvalueRef::bind(field_ptr!(this, adj_)), b as usize) })
                .as_pointer())
            .bind_lvalue(),
            Graph_int__Edge { to: a, w: w },
        );
    }
    pub fn dijkstra(this: LvalueRef<Const<Self>>, __return: Ptr<CxxVector<i32>>, s: i32) {
        let this = this.const_cast();
        let s: Value<i32> = Rc::new(RefCell::new(s));
        let inf: Value<i32> = Rc::new(RefCell::new(<i32>::MAX));
        object!(d, CxxVector<i32>, |d| {
            temporary!(__tmp_26: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_26 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_183(
                    d.clone(),
                    { ((*this.upgrade().deref()).adj_).size() },
                    LvalueRef::bind(inf.as_pointer()),
                    LvalueRef::bind(__tmp_26.as_pointer()),
                )
            }
        });
        object!(q, std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::constructor_1());
        {
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::emplace_19_int_ref_int_ref ( LvalueRef::bind(q .as_pointer() ) , LvalueRef ::bind ( match ({ 0  },  { ( *d.borrow()  ).element( {   (*s.borrow()) as usize    } ) }  ) { (__tmp_28, __tmp_27) => { __tmp_27.write(__tmp_28); __tmp_27 } } ) , LvalueRef ::bind ( s .as_pointer() ) , )
        };
        'loop_: while !({
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::empty ( LvalueRef::bind(q .as_pointer() ) , )
        }) {
            object!(__decomp_184, (Value<i32>, Value<i32>), |__decomp_184| {
                Constructor::construct( __decomp_184.clone() , (((  { std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::top ( LvalueRef::bind(q .as_pointer() ) , ) }   ).const_cast() ).bind_lvalue_const(),))
            });
            let c: Ptr<i32> = { (*__decomp_184.borrow()).get_value::<0>().as_pointer() };
            let u: Ptr<i32> = { (*__decomp_184.borrow()).get_value::<1>().as_pointer() };
            {
                std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::pop ( LvalueRef::bind(q .as_pointer() ) , )
            };
            if (c.read()) > (({ (*d.borrow()).element((u.read()) as usize) }).read()) {
                continue 'loop_;
            }
            {
                let __range3: Ptr<CxxVector<Graph_int__Edge>> =
                    { ((*this.upgrade().deref()).adj_).element((u.read()) as usize) };
                let __begin0: Value<RandomAccessIterator<Graph_int__Edge>> =
                    Rc::new(RefCell::new((*__range3.upgrade().deref()).begin()));
                let __end0: Value<RandomAccessIterator<Graph_int__Edge>> =
                    Rc::new(RefCell::new((*__range3.upgrade().deref()).end()));
                'loop_: for _ in Iterator::new(
                    (__begin0.as_pointer()).bind_lvalue(),
                    (__end0.as_pointer()).bind_lvalue_const(),
                ) {
                    let __decomp_185: Ptr<Graph_int__Edge> =
                        (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                            .const_cast();
                    {
                        let mut nc: i32 = (c.read()) + field!(__decomp_185, w).read();
                        if nc
                            < (({
                                (*d.borrow()).element(field!(__decomp_185, to).read() as usize)
                            })
                            .read())
                        {
                            {
                                temporary!(__tmp_29: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __object = q.as_pointer();
                                    temporary!(
                                        __tmp_29 = Rc::new(RefCell::new((
                                            Rc::new(RefCell::new({
                                                match ({ nc }, {
                                                    {
                                                        (*d.borrow()).element(
                                                            field!(__decomp_185, to).read()
                                                                as usize,
                                                        )
                                                    }
                                                }) {
                                                    (__tmp_30, __tmp_31) => {
                                                        __tmp_31.with_mut(|__tmp_31| {
                                                            (*__tmp_31) = __tmp_30;
                                                            *__tmp_31
                                                        })
                                                    }
                                                }
                                            })),
                                            Rc::new(RefCell::new(field!(__decomp_185, to).read()))
                                        )))
                                    );
                                    std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int_____std_greater_std_pair_int__int___::push_18 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_29.as_pointer() ) , )
                                }
                            };
                        }
                    }
                }
            }
        }
        CxxVector::construct(__return.clone(), ((d.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn mst(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        object!(es, std_set_std_tuple_int__int__int___std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int___::constructor_1());
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while (*i.borrow()) < ((((*this.upgrade().deref()).adj_).size()) as i32) {
                'for_body: {
                    {
                        let __range3: Ptr<CxxVector<Graph_int__Edge>> = {
                            ((*this.upgrade().deref()).adj_).element({ (*i.borrow()) as usize })
                        };
                        let __begin0: Value<RandomAccessIterator<Graph_int__Edge>> =
                            Rc::new(RefCell::new((*__range3.upgrade().deref()).begin()));
                        let __end0: Value<RandomAccessIterator<Graph_int__Edge>> =
                            Rc::new(RefCell::new((*__range3.upgrade().deref()).end()));
                        'loop_: for _ in Iterator::new(
                            (__begin0.as_pointer()).bind_lvalue(),
                            (__end0.as_pointer()).bind_lvalue_const(),
                        ) {
                            let e: Ptr<Graph_int__Edge> = (Indirection::indirection(
                                (__begin0.as_pointer()).bind_lvalue_const(),
                            ))
                            .const_cast();
                            if { *i.borrow() } < { field!(e, to).read() } {
                                {
                                    temporary!(__tmp_32: Value<std_tuple_int__int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        let __v: Value<(Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __object = field_ptr!(es.as_pointer(), __base);
                                            temporary!(
                                                __tmp_32,
                                                std_tuple_int__int__int_::constructor_3_1(
                                                    __tmp_32.as_pointer(),
                                                    LvalueRef::bind(field_ptr!(e, w)),
                                                    LvalueRef::bind(i.as_pointer()),
                                                    LvalueRef::bind(field_ptr!(e, to))
                                                )
                                            );
                                            std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::insert_38 ( LvalueRef::bind(__object) , __v.as_pointer() , RvalueRef ::bind ( __tmp_32.as_pointer() ) , )
                                        };
                                    }
                                };
                            }
                        }
                    }
                }
                (*i.borrow_mut()).prefix_inc();
            }
        }
        object!(p, CxxVector<i32>, |p| {
            temporary!(__tmp_33: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_33 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_186(
                    p.clone(),
                    { ((*this.upgrade().deref()).adj_).size() },
                    LvalueRef::bind(__tmp_33.as_pointer()),
                )
            }
        });
        {
            temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_34 = Rc::new(RefCell::new((*p.borrow()).begin())));
                temporary!(__tmp_35 = Rc::new(RefCell::new((*p.borrow()).end())));
                iota_187(
                    ParameterObject::bind(__tmp_34.as_pointer()),
                    ParameterObject::bind(__tmp_35.as_pointer()),
                    0,
                )
            }
        };
        let find: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
            Generic,
            {
                let p: Ptr<CxxVector<i32>> = p.as_pointer();
            },
            |self_: LvalueRef<FnPtr<Generic>>, mut x: i32| -> i32 {
                let self_ = self_.as_pointer();
                return if (({ (*p.upgrade().deref()).element(x as usize) }).read()) == x {
                    x
                } else {
                    {
                        match (
                            {
                                {
                                    ({ (*self_.upgrade().deref()).clone() })
                                        .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                                        .call(
                                            LvalueRef::bind((self_).clone()),
                                            ({ (*p.upgrade().deref()).element(x as usize) }).read(),
                                        )
                                }
                            },
                            { { (*p.upgrade().deref()).element(x as usize) } },
                        ) {
                            (__tmp_36, __tmp_37) => __tmp_37.with_mut(|__tmp_37| {
                                (*__tmp_37) = __tmp_36;
                                *__tmp_37
                            }),
                        }
                    }
                };
            }
        )));
        let mut t: i32 = 0_i32;
        {
            let __begin0: Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_> =
                Rc::new(RefCell::new({
                    std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(es .as_pointer() , __base) ) , )
                }));
            let __end0: Value<std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_> =
                Rc::new(RefCell::new({
                    std___cpp2rust_tree_std_tuple_int__int__int___std_tuple_int__int__int___std___cpp2rust_key_of_set_std_tuple_int__int__int____std_less_std_tuple_int__int__int____std_allocator_std_tuple_int__int__int____true_::end_21 ( LvalueRef::bind(field_ptr!(es .as_pointer() , __base) ) , )
                }));
            'loop_: while !({
                operator_eq_69(
                    LvalueRef::bind(__begin0.as_pointer()),
                    LvalueRef::bind(__end0.as_pointer()),
                )
            }) {
                'for_body: {
                    let __decomp_188 : Value<std_tuple_int__int__int_ > = Rc::new(RefCell::new(( *(  { std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) }   ).const_cast().upgrade().deref()  ).clone() )) ;
                    let w: Ptr<i32> =
                        ({ get_19(RvalueRef::bind(__decomp_188.as_pointer())) }).as_pointer();
                    let a: Ptr<i32> =
                        ({ get_20(RvalueRef::bind(__decomp_188.as_pointer())) }).as_pointer();
                    let b: Ptr<i32> =
                        ({ get_21(RvalueRef::bind(__decomp_188.as_pointer())) }).as_pointer();
                    let __rhs = {
                        (*find.borrow())
                            .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                            .call(LvalueRef::bind(find.as_pointer()), a.read())
                    };
                    a.write(__rhs);
                    let __rhs = {
                        (*find.borrow())
                            .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                            .call(LvalueRef::bind(find.as_pointer()), b.read())
                    };
                    b.write(__rhs);
                    if (a.read()) != (b.read()) {
                        let __rhs = b.read();
                        ({ (*p.borrow()).element((a.read()) as usize) }).write(__rhs);
                        t += w.read();
                    }
                }
                std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_::operator_inc_6(
                    LvalueRef::bind(__begin0.as_pointer()),
                );
            }
        }
        return t;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Graph_int_>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, adj_),
            ((field_ptr!(_a0, adj_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, adj_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Num {
    #[offset(0)]
    pub v: f64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Var {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl Var {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Var>) {
        let _a0 = _a0.as_pointer();
        field!(this, n).write(field!(_a0, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
    }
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(80)]
pub struct Add { #[offset(0)] #[byte_size(40)] pub l : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , #[offset(40)] #[byte_size(40)] pub r : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , }
impl Add {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Add>) {
        let _a0 = _a0.as_pointer();
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(field_ptr!(this, l), RvalueRef::bind(field_ptr!(_a0 , l) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(field_ptr!(this, r), RvalueRef::bind(field_ptr!(_a0 , r) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(field_ptr!(this, l)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(field_ptr!(this, r)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(80)]
pub struct Mul { #[offset(0)] #[byte_size(40)] pub l : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , #[offset(40)] #[byte_size(40)] pub r : std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ , }
impl Mul {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Mul>) {
        let _a0 = _a0.as_pointer();
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(field_ptr!(this, l), RvalueRef::bind(field_ptr!(_a0 , l) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_3(field_ptr!(this, r), RvalueRef::bind(field_ptr!(_a0 , r) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(field_ptr!(this, l)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
            }
        });
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_1(field_ptr!(this, r)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: FnPtr<fn(LvalueRef<Const<Num>>) -> f64>,
    #[offset(0)]
    #[byte_size(8)]
    pub __base_1: FnPtr<fn(LvalueRef<Const<Var>>) -> f64>,
    #[offset(8)]
    #[byte_size(8)]
    pub __base_2: FnPtr<fn(LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__>>) -> f64>,
    #[offset(16)]
    #[byte_size(8)]
    pub __base_3: FnPtr<fn(LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__>>) -> f64>,
}
pub fn eval_189(
    e: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    env: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ >>,
) -> f64 {
    let e = e.const_cast();
    let env = env.const_cast();
    return {
        temporary!(__tmp_38: Value<overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_38 = Rc::new(RefCell::new(overloaded__lambda_at_program_graphs_cpp_101_32____lambda_at_program_graphs_cpp_102_32____lambda_at_program_graphs_cpp_103_32____lambda_at_program_graphs_cpp_106_32__ { __base : FnPtr::<fn(LvalueRef<Const<Num >>,) -> f64 >::new ( | n: LvalueRef<Const<Num >>, | -> f64 { { let n = n.const_cast(); return field!(n, v).read() ;
} } ) , __base_1 : lambda! ( { let env : Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > = (env ).clone() ;
} , | v: LvalueRef<Const<Var >>, | -> f64 { let v = v.const_cast(); return  (  { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::at_7 ( LvalueRef::bind((env ).clone()) , LvalueRef ::bind ( field_ref!(v , n).as_pointer() ) , ) }   ).const_cast().read()  ;
} ) , __base_2 : lambda! ( { let env : Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > = (env ).clone() ;
} , | a: LvalueRef<Const<std_unique_ptr_Add__std_default_delete_Add__ >>, | -> f64 { let a = a.const_cast(); return  {   { eval_189 ( LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind((a ).clone()) , ) }   , l) ) , LvalueRef ::bind ( (env ).clone() ) , ) }    } + {   { eval_189 ( LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind((a ).clone()) , ) }   , r) ) , LvalueRef ::bind ( (env ).clone() ) , ) }    }  ;
} ) , __base_3 : lambda! ( { let env : Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > = (env ).clone() ;
} , | m: LvalueRef<Const<std_unique_ptr_Mul__std_default_delete_Mul__ >>, | -> f64 { let m = m.const_cast(); return  {   { eval_189 ( LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind((m ).clone()) , ) }   , l) ) , LvalueRef ::bind ( (env ).clone() ) , ) }    } * {   { eval_189 ( LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind((m ).clone()) , ) }   , r) ) , LvalueRef ::bind ( (env ).clone() ) , ) }    }  ;
} ) , } )));
            visit_180(
                RvalueRef::bind(__tmp_38.as_pointer()),
                LvalueRef::bind((e).clone()),
            )
        }
    };
}
pub fn copy_190(
    __return: Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
    e: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
) {
    let e = e.const_cast();
    {
        let mut n: Ptr<Num> = { get_if_177((e).clone()) };
        if !(n).is_null() {
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_2(__return.clone(), LvalueRef::bind((n ).clone() )) ;
            return;
        }
    }
    {
        let mut v: Ptr<Var> = { get_if_178((e).clone()) };
        if !(v).is_null() {
            std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_3(__return.clone(), LvalueRef::bind((v ).clone() )) ;
            return;
        }
    }
    {
        let mut a: Ptr<std_unique_ptr_Add__std_default_delete_Add__> = { get_if_179((e).clone()) };
        if !(a).is_null() {
            {
                temporary!(__tmp_40: Value<Add > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_39: Value<std_unique_ptr_Add__std_default_delete_Add__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(__return.clone(), RvalueRef::bind(temporary!(__tmp_39,   { temporary!(__tmp_40, {   { copy_190 ( field_ptr!(__tmp_40.as_pointer(), l) , LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind((  a   ).clone()) , ) }   , l) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_40.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } });   { copy_190 ( field_ptr!(__tmp_40.as_pointer(), r) , LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Add__std_default_delete_Add__ :: operator_arrow ( LvalueRef::bind((  a   ).clone()) , ) }   , r) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_40.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_72 ( __tmp_39.as_pointer() , RvalueRef ::bind ( __tmp_40.as_pointer() ) , ) }   ) ))
            };
            return;
        }
    }
    let m: Ptr<std_unique_ptr_Mul__std_default_delete_Mul__> =
        ({ get_173(LvalueRef::bind((e).clone())) }).const_cast();
    {
        temporary!(__tmp_42: Value<Mul > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<std_unique_ptr_Mul__std_default_delete_Mul__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(__return.clone(), RvalueRef::bind(temporary!(__tmp_41,   { temporary!(__tmp_42, {   { copy_190 ( field_ptr!(__tmp_42.as_pointer(), l) , LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind((m ).clone()) , ) }   , l) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_42.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } });   { copy_190 ( field_ptr!(__tmp_42.as_pointer(), r) , LvalueRef ::bind ( field_ptr!(  { std_unique_ptr_Mul__std_default_delete_Mul__ :: operator_arrow ( LvalueRef::bind((m ).clone()) , ) }   , r) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_42.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_73 ( __tmp_41.as_pointer() , RvalueRef ::bind ( __tmp_42.as_pointer() ) , ) }   ) ))
    };
    return;
}
pub fn diff_191(
    __return: Ptr< std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
    e: LvalueRef<Const<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >>,
    x: LvalueRef<Const<Vec<i8>>>,
) {
    let e = e.const_cast();
    let x = x.const_cast();
    'switch: {
        match {
            {
                std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::index ( LvalueRef::bind((e ).clone()) , )
            }
        } {
            __v if __v == 0_usize => {
                {
                    temporary!(__tmp_43: Value<Num > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_6(__return.clone(), RvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(Num { v : 0_f64 , } ))) ))
                };
                return;
            }
            __v if __v == 1_usize => {
                {
                    temporary!(__tmp_44: Value<Num > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_6(__return.clone(), RvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(Num { v : if (&(*(  { get_172 ( LvalueRef ::bind ( (e ).clone() ) , ) }   ).const_cast().upgrade().deref()) . n ) == (&(*x.upgrade().deref()) ) { 1_f64 } else { 0_f64 } , } ))) ))
                };
                return;
            }
            __v if __v == 2_usize => {
                let a: Ptr<Add> = ({
                    std_unique_ptr_Add__std_default_delete_Add__::operator_deref(LvalueRef::bind(
                        ({ get_171(LvalueRef::bind((e).clone())) }).const_cast(),
                    ))
                })
                .as_pointer();
                {
                    temporary!(__tmp_46: Value<Add > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_45: Value<std_unique_ptr_Add__std_default_delete_Add__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(__return.clone(), RvalueRef::bind(temporary!(__tmp_45,   { temporary!(__tmp_46, {   { diff_191 ( field_ptr!(__tmp_46.as_pointer(), l) , LvalueRef ::bind ( field_ptr!(a , l) ) , LvalueRef ::bind ( (x ).clone() ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_46.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } });   { diff_191 ( field_ptr!(__tmp_46.as_pointer(), r) , LvalueRef ::bind ( field_ptr!(a , r) ) , LvalueRef ::bind ( (x ).clone() ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_46.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_72 ( __tmp_45.as_pointer() , RvalueRef ::bind ( __tmp_46.as_pointer() ) , ) }   ) ))
                };
                return;
            }
            _ => {
                let m: Ptr<Mul> = ({
                    std_unique_ptr_Mul__std_default_delete_Mul__::operator_deref(LvalueRef::bind(
                        ({ get_170(LvalueRef::bind((e).clone())) }).const_cast(),
                    ))
                })
                .as_pointer();
                {
                    temporary!(__tmp_50: Value<Mul > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_49: Value<std_unique_ptr_Mul__std_default_delete_Mul__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_52: Value<Mul > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_51: Value<std_unique_ptr_Mul__std_default_delete_Mul__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_48: Value<Add > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_47: Value<std_unique_ptr_Add__std_default_delete_Add__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(__return.clone(), RvalueRef::bind(temporary!(__tmp_47,   { temporary!(__tmp_48, { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(field_ptr!(__tmp_48.as_pointer(), l), RvalueRef::bind(temporary!(__tmp_49,   { temporary!(__tmp_50, {   { diff_191 ( field_ptr!(__tmp_50.as_pointer(), l) , LvalueRef ::bind ( field_ptr!(m , l) ) , LvalueRef ::bind ( (x ).clone() ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_50.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } });   { copy_190 ( field_ptr!(__tmp_50.as_pointer(), r) , LvalueRef ::bind ( field_ptr!(m , r) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_50.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_73 ( __tmp_49.as_pointer() , RvalueRef ::bind ( __tmp_50.as_pointer() ) , ) }   ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_48.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(field_ptr!(__tmp_48.as_pointer(), r), RvalueRef::bind(temporary!(__tmp_51,   { temporary!(__tmp_52, {   { copy_190 ( field_ptr!(__tmp_52.as_pointer(), l) , LvalueRef ::bind ( field_ptr!(m , l) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_52.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } });   { diff_191 ( field_ptr!(__tmp_52.as_pointer(), r) , LvalueRef ::bind ( field_ptr!(m , r) ) , LvalueRef ::bind ( (x ).clone() ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_52.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_73 ( __tmp_51.as_pointer() , RvalueRef ::bind ( __tmp_52.as_pointer() ) , ) }   ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_48.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_72 ( __tmp_47.as_pointer() , RvalueRef ::bind ( __tmp_48.as_pointer() ) , ) }   ) ))
                };
                return;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pt {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pt {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Pt>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ field!(this, x).read() } == { field!(o, x).read() })
            && ({ field!(this, y).read() } == { field!(o, y).read() });
    }
}
pub fn life_192(
    cells: ParameterObject<
        std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__,
    >,
    mut gens: i32,
) -> i32 {
    let cells = cells.as_pointer();
    'loop_: while gens.postfix_dec() != 0 {
        object!(n, std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___::constructor_1());
        {
            let __begin2: Value<std___cpp2rust_hash_iterator_Pt__true_> = Rc::new(RefCell::new({
                std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::begin_21 ( LvalueRef::bind(field_ptr!(cells , __base) ) , )
            }));
            let __end2: Value<std___cpp2rust_hash_iterator_Pt__true_> = Rc::new(RefCell::new({
                std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::end_24 ( LvalueRef::bind(field_ptr!(cells , __base) ) , )
            }));
            'loop_: while !({
                operator_eq_79(
                    LvalueRef::bind(__begin2.as_pointer()),
                    LvalueRef::bind(__end2.as_pointer()),
                )
            }) {
                'for_body: {
                    let c: Ptr<Pt> = ({
                        std___cpp2rust_hash_iterator_Pt__true_::operator_deref(LvalueRef::bind(
                            __begin2.as_pointer(),
                        ))
                    })
                    .const_cast();
                    {
                        let mut dx: i32 = -1_i32;
                        'loop_: while dx <= 1 {
                            'for_body: {
                                {
                                    let mut dy: i32 = -1_i32;
                                    'loop_: while dy <= 1 {
                                        'for_body: {
                                            if (dx != 0) || (dy != 0) {
                                                {
                                                    temporary!(__tmp_53: Value<Pt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                    (  { temporary!(__tmp_53 = Rc::new(RefCell::new(Pt { x : ({ field!(c, x).read()  } + { dx  }) , y : ({ field!(c, y).read()  } + { dy  }) , } ))); std_unordered_map_Pt__int__std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int___ :: operator_index_4 ( LvalueRef::bind(n .as_pointer() ) , RvalueRef ::bind ( __tmp_53.as_pointer() ) , ) }   ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); })
                                                };
                                            }
                                        }
                                        dy.prefix_inc();
                                    }
                                }
                            }
                            dx.prefix_inc();
                        }
                    }
                }
                std___cpp2rust_hash_iterator_Pt__true_::operator_inc_6(LvalueRef::bind(
                    __begin2.as_pointer(),
                ));
            }
        }
        object!(
            next,
            std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__::constructor_1(
            )
        );
        {
            let __begin2: Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_> =
                Rc::new(RefCell::new({
                    std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , )
                }));
            let __end2: Value<std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_> =
                Rc::new(RefCell::new({
                    std___cpp2rust_hash_table_Pt__std_pair_const_Pt__int___std___cpp2rust_key_of_map_Pt__int___std_hash_Pt___std_equal_to_Pt___std_allocator_std_pair_const_Pt__int____true_::end_24 ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , )
                }));
            'loop_: while !({
                operator_eq_80(
                    LvalueRef::bind(__begin2.as_pointer()),
                    LvalueRef::bind(__end2.as_pointer()),
                )
            }) {
                'for_body: {
                    let __decomp_193 : Ptr< (Value<Pt>, Value<i32>) > = (  { std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ :: operator_deref ( LvalueRef::bind(__begin2 .as_pointer() ) , ) }   ).as_pointer() ;
                    let p: Ptr<Pt> = {
                        (*__decomp_193.upgrade().deref())
                            .get_value::<0>()
                            .as_pointer()
                    };
                    let k: Ptr<i32> = {
                        (*__decomp_193.upgrade().deref())
                            .get_value::<1>()
                            .as_pointer()
                    };
                    if ((k.read()) == 3)
                        || (((k.read()) == 2)
                            && (({
                                std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::count ( LvalueRef::bind(field_ptr!(cells , __base) ) , LvalueRef ::bind ( (p ).clone() ) , )
                            }) != 0))
                    {
                        {
                            let __v: Value<(
                                Value<std___cpp2rust_hash_iterator_Pt__true_>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::insert_41 ( LvalueRef::bind(field_ptr!(next .as_pointer() , __base) ) , __v.as_pointer() , LvalueRef ::bind ( (p ).clone() ) , )
                            };
                        };
                    }
                }
                std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_::operator_inc_6(
                    LvalueRef::bind(__begin2.as_pointer()),
                );
            }
        }
        assign!(cells = RvalueRef(next));
    }
    let mut s: i32 = 0;
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_Pt__true_> = Rc::new(RefCell::new({
            std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::begin_21 ( LvalueRef::bind(field_ptr!(cells , __base) ) , )
        }));
        let __end1: Value<std___cpp2rust_hash_iterator_Pt__true_> = Rc::new(RefCell::new({
            std___cpp2rust_hash_table_Pt__Pt__std___cpp2rust_key_of_set_Pt___std_hash_Pt___std_equal_to_Pt___std_allocator_Pt___true_::end_24 ( LvalueRef::bind(field_ptr!(cells , __base) ) , )
        }));
        'loop_: while !({
            operator_eq_79(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let c: Ptr<Pt> = ({
                    std___cpp2rust_hash_iterator_Pt__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast();
                s += { field!(c, x).read() * 10 } + { field!(c, y).read() };
            }
            std___cpp2rust_hash_iterator_Pt__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    return s;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct Mat_long__2__2_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(2, 2)]
    pub a: Box<[Box<[i64]>]>,
}
impl Mat_long__2__2_ {
    pub fn operator_call_1(this: LvalueRef<Self>, mut r: usize, mut c: usize) -> LvalueRef<i64> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, a).offset(r).decay().offset(c));
    }
    pub fn operator_call_2(
        this: LvalueRef<Const<Self>>,
        mut r: usize,
        mut c: usize,
    ) -> LvalueRef<Const<i64>> {
        let this = this.const_cast();
        return LvalueRef::bind(array_field_ptr!(this, a).offset(r).decay().offset(c));
    }
    pub fn id() -> Mat_long__2__2_ {
        const _: () = assert!(2_u64 == 2_u64, "R == C");;
        let m: Value<Mat_long__2__2_> = Rc::new(RefCell::new(<Mat_long__2__2_>::default()));
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (2_u64 as usize) {
                'for_body: {
                    ({ Mat_long__2__2_::operator_call_1(LvalueRef::bind(m.as_pointer()), i, i) })
                        .as_pointer()
                        .write(1_i64);
                }
                i.prefix_inc();
            }
        }
        return (*m.borrow()).clone();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_mul_3_2(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Mat_long__2__2_>>,
    ) -> Mat_long__2__2_ {
        let this = this.const_cast();
        let o = o.const_cast();
        let m: Value<Mat_long__2__2_> = Rc::new(RefCell::new(<Mat_long__2__2_>::default()));
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (2_u64 as usize) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while j < (2_u64 as usize) {
                            'for_body: {
                                {
                                    let mut k: usize = 0_usize;
                                    'loop_: while k < (2_u64 as usize) {
                                        'for_body: {
                                            let __rhs = {
                                                (*this.upgrade().deref()).a[(i) as usize]
                                                    [(k) as usize]
                                            } * {
                                                ({
                                                    Mat_long__2__2_::operator_call_2(
                                                        LvalueRef::bind((o).clone()),
                                                        k,
                                                        j,
                                                    )
                                                })
                                                .const_cast()
                                                .read()
                                            };
                                            {
                                                ({
                                                    Mat_long__2__2_::operator_call_1(
                                                        LvalueRef::bind(m.as_pointer()),
                                                        i,
                                                        j,
                                                    )
                                                })
                                                .as_pointer()
                                                .with_mut(|__v| *__v = *__v + __rhs)
                                            };
                                        }
                                        k.prefix_inc();
                                    }
                                }
                            }
                            j.prefix_inc();
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        return (*m.borrow()).clone();
    }
}
impl Default for Mat_long__2__2_ {
    fn default() -> Self {
        {
            Mat_long__2__2_ {
                a: Box::<[_]>::from([Box::<[_]>::from([0; 2]), Box::<[_]>::from([0; 2])]),
            }
        }
    }
}
pub fn power_194(b: Mat_long__2__2_, mut n: u32) -> Mat_long__2__2_ {
    let b: Value<Mat_long__2__2_> = Rc::new(RefCell::new(b));
    let r: Value<Mat_long__2__2_> = Rc::new(RefCell::new({ Mat_long__2__2_::id() }));
    'loop_: while n != 0 {
        'for_body: {
            if (n & 1_u32) != 0 {
                let __rhs = {
                    Mat_long__2__2_::operator_mul_3_2(
                        LvalueRef::bind(r.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                };
                (*r.borrow_mut()) = __rhs;
            }
        }
        {
            n >>= 1;
            let __rhs = {
                Mat_long__2__2_::operator_mul_3_2(
                    LvalueRef::bind(b.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            };
            (*b.borrow_mut()) = __rhs
        };
    }
    return (*r.borrow()).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(g, Graph_int_::constructor_1(5));
    {
        Graph_int_::add(LvalueRef::bind(g.as_pointer()), 0, 1, 4)
    };
    {
        Graph_int_::add(LvalueRef::bind(g.as_pointer()), 0, 2, 1)
    };
    {
        Graph_int_::add(LvalueRef::bind(g.as_pointer()), 2, 1, 2)
    };
    {
        Graph_int_::add(LvalueRef::bind(g.as_pointer()), 1, 3, 5)
    };
    {
        temporary!(__tmp_54: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxVector<i32>> = temporary!(__tmp_54, {
            Graph_int_::dijkstra(LvalueRef::bind(g.as_pointer()), __tmp_54.as_pointer(), 0)
        });
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut d: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            {
                {
                    let mut __tmp_55 = { if d == <i32>::MAX { -1_i32 } else { d } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_55));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        {
            let mut __tmp_56 = { { Graph_int_::mst(LvalueRef::bind(g.as_pointer())) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_56));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(e,  std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___  , |e| { temporary!(__tmp_59: Value<Var > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_62: Value<Var > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_63: Value<Num > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_61: Value<Add > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_60: Value<std_unique_ptr_Add__std_default_delete_Add__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_58: Value<Mul > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_57: Value<std_unique_ptr_Mul__std_default_delete_Mul__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_5(e.clone(), RvalueRef::bind(temporary!(__tmp_57,   { temporary!(__tmp_58, { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_7(field_ptr!(__tmp_58.as_pointer(), l), RvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(Var { n : {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} , } ))) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_58.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_4(field_ptr!(__tmp_58.as_pointer(), r), RvalueRef::bind(temporary!(__tmp_60,   { temporary!(__tmp_61, { std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_7(field_ptr!(__tmp_61.as_pointer(), l), RvalueRef::bind(temporary!(__tmp_62 = Rc::new(RefCell::new(Var { n : {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} , } ))) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_61.as_pointer(), l); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::constructor_4_6(field_ptr!(__tmp_61.as_pointer(), r), RvalueRef::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(Num { v : 3_f64 , } ))) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_61.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_72 ( __tmp_60.as_pointer() , RvalueRef ::bind ( __tmp_61.as_pointer() ) , ) }   ) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(__tmp_58.as_pointer(), r); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); } ); make_unique_73 ( __tmp_57.as_pointer() , RvalueRef ::bind ( __tmp_58.as_pointer() ) , ) }   ) ))  });
    {
        temporary!(__tmp_68: Value<Box<[ (Value<Vec<i8>>, Value<f64>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_67: Value<CxxInitializerList<(Value<Vec<i8>>, Value<f64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<std_variant_Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<Box<[ (Value<Vec<i8>>, Value<f64>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_73: Value<CxxInitializerList<(Value<Vec<i8>>, Value<f64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    {
                        let mut __tmp_65 = {
                            {
                                temporary!(__tmp_66, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_11(__tmp_66.as_pointer(), ParameterObject::bind(temporary!(__tmp_67 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_68 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new(   2 as f64    ))) , ] ) ))).decay()  , 1) )))) ) );
                                eval_189(
                                    LvalueRef::bind(e.as_pointer()),
                                    LvalueRef::bind(__tmp_66.as_pointer()),
                                )
                            }
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_65));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        libcc2rs::cout()
                    }
                },
                {
                    {
                        temporary!(__tmp_70, {
                            temporary!(
                                __tmp_71 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            );
                            diff_191(
                                __tmp_70.as_pointer(),
                                LvalueRef::bind(e.as_pointer()),
                                LvalueRef::bind(__tmp_71.as_pointer()),
                            )
                        });
                        temporary!(__tmp_72, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_11(__tmp_72.as_pointer(), ParameterObject::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_74 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new(   2 as f64    ))) , ] ) ))).decay()  , 1) )))) ) );
                        eval_189(
                            LvalueRef::bind(__tmp_70.as_pointer()),
                            LvalueRef::bind(__tmp_72.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_64, mut __tmp_69) => {
                    __tmp_64.with_mut(|__v: &mut Stream| __v.put(__tmp_69));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        {
            temporary!(__tmp_75: Value<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_75, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____double__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___::constructor_1(__tmp_75.as_pointer()) );
                eval_189(
                    LvalueRef::bind(e.as_pointer()),
                    LvalueRef::bind(__tmp_75.as_pointer()),
                )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"unbound\n")))
                    });
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_79: Value<Box<[ Pt ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_78: Value<CxxInitializerList<Pt> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<std_hash_Pt_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<std_equal_to_Pt_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<CxxAllocator<Pt> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_76 = {
                    {
                        temporary!(__tmp_77, std_unordered_set_Pt__std_hash_Pt___std_equal_to_Pt___std_allocator_Pt__::constructor_13(__tmp_77.as_pointer(), ParameterObject::bind(temporary!(__tmp_78 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_79 = Rc::new(RefCell::new(Box::<[_]>::from( [ Pt { x : 1 , y : 0 , } , Pt { x : 2 , y : 1 , } , Pt { x : 0 , y : 2 , } , Pt { x : 1 , y : 2 , } , Pt { x : 2 , y : 2 , } , ] ) ))).decay()  , 5) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_80 = Rc::new(RefCell::new(<std_hash_Pt_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(<std_equal_to_Pt_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_82 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                        life_192(ParameterObject::bind(__tmp_77.as_pointer()), 8)
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_76));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let fib: Value<Mat_long__2__2_> = Rc::new(RefCell::new({
        power_194(
            Mat_long__2__2_ {
                a: Box::<[_]>::from([
                    Box::<[_]>::from([1_i64, 1_i64]),
                    Box::<[_]>::from([1_i64, 0_i64]),
                ]),
            },
            50_u32,
        )
    }));
    const _: () = assert!(true, "fib(0, 1) == 12586269025");;
    {
        {
            let mut __tmp_83 = {
                ({
                    Mat_long__2__2_::operator_call_2(
                        LvalueRef::bind(fib.as_pointer()),
                        0_usize,
                        1_usize,
                    )
                })
                .const_cast()
                .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_83));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn heap_rise_195(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<(Value<i32>, Value<i32>)>,
    comp: std_greater_std_pair_int__int__,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<std_greater_std_pair_int__int__> = Rc::new(RefCell::new(comp));
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            std_greater_std_pair_int__int__::operator_call(
                LvalueRef::bind(comp.as_pointer()),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_84,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_84).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        hole = parent;
    }
    MoveAssignable::move_assign(
        ({
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        })
        .bind_lvalue(),
        ((value).clone()).bind_rvalue(),
    )
    .as_pointer();
}
pub fn heap_adjust_196(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<(Value<i32>, Value<i32>)>,
    comp: std_greater_std_pair_int__int__,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<std_greater_std_pair_int__int__> = Rc::new(RefCell::new(comp));
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            std_greater_std_pair_int__int__::operator_call(
                LvalueRef::bind(comp.as_pointer()),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        } {
            child.prefix_dec();
        }
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_85,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_85).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_86,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_86).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_87: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_87,
                Constructor::construct(
                    __tmp_87.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_195(
                ParameterObject::bind(__tmp_87.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
                { *comp.borrow() },
            )
        }
    };
}
pub fn push_heap_74(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    mut comp: std_greater_std_pair_int__int__,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        object!(value, (Value<i32>, Value<i32>), |value| {
            Constructor::construct(
                value.clone(),
                (({
                    let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_rvalue(),),
            )
        });
        {
            temporary!(__tmp_88: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_88,
                    Constructor::construct(
                        __tmp_88.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_195(
                    ParameterObject::bind(__tmp_88.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    comp,
                )
            }
        };
    }
}
pub fn pop_heap_75(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    mut comp: std_greater_std_pair_int__int__,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        object!(value, (Value<i32>, Value<i32>), |value| {
            Constructor::construct(
                value.clone(),
                (({
                    let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_rvalue(),),
            )
        });
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_89,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_89).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        {
            temporary!(__tmp_90: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_90,
                    Constructor::construct(
                        __tmp_90.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_196(
                    ParameterObject::bind(__tmp_90.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    comp,
                )
            }
        };
    }
}
pub fn iota_187(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(value);
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn raw_address_197(object: LvalueRef<Num>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_198(object: LvalueRef<Var>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_199(object: LvalueRef<std_unique_ptr_Add__std_default_delete_Add__>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_200(object: LvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_201(
    object: LvalueRef<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn allocator_operator_EqualEqual_202(
    _a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    _a1: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_203(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<Graph_int__Edge>>>>,
    _a1: LvalueRef<Const<CxxAllocator<CxxVector<Graph_int__Edge>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn construct_at_83(mut location: Ptr<Num>, args: RvalueRef<Num>) -> Ptr<Num> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_197(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Num>();
            (__p.clone()).write(*args.upgrade().deref());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_85(mut location: Ptr<Var>, args: RvalueRef<Var>) -> Ptr<Var> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_198(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Var>();
            Var::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_87(
    mut location: Ptr<std_unique_ptr_Add__std_default_delete_Add__>,
    args: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__>,
) -> Ptr<std_unique_ptr_Add__std_default_delete_Add__> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_199(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_unique_ptr_Add__std_default_delete_Add__>();
            std_unique_ptr_Add__std_default_delete_Add__::constructor_6(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_89(
    mut location: Ptr<std_unique_ptr_Mul__std_default_delete_Mul__>,
    args: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__>,
) -> Ptr<std_unique_ptr_Mul__std_default_delete_Mul__> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_200(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_unique_ptr_Mul__std_default_delete_Mul__>();
            std_unique_ptr_Mul__std_default_delete_Mul__::constructor_6(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_204 ( mut location : Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > , args_1: LvalueRef<Const<std_in_place_index_t_0_ >>, args_2: RvalueRef<Num >, ) -> Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_201 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >();
            std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_2(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_205 ( mut location : Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > , args_1: LvalueRef<Const<std_in_place_index_t_1_ >>, args_2: RvalueRef<Var >, ) -> Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_201 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >();
            std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_7(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_206 ( mut location : Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > , args_1: LvalueRef<Const<std_in_place_index_t_2_ >>, args_2: RvalueRef<std_unique_ptr_Add__std_default_delete_Add__ >, ) -> Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_201 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >();
            std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_5(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_207 ( mut location : Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ > , args_1: LvalueRef<Const<std_in_place_index_t_3_ >>, args_2: RvalueRef<std_unique_ptr_Mul__std_default_delete_Mul__ >, ) -> Ptr< std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_201 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___ >();
            std___cpp2rust_union_false__Num__Var__std_unique_ptr_Add__std_default_delete_Add____std_unique_ptr_Mul__std_default_delete_Mul___::construct_6(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn throwing_allocator_allocate_208(
    self_: LvalueRef<CxxAllocator<Graph_int__Edge>>,
    mut n: usize,
) -> Ptr<Graph_int__Edge> {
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
            throwing___throw_bad_alloc_209()
        };
    }
    return <CxxAllocator<Graph_int__Edge> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing_allocator_allocate_210(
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
            throwing___throw_bad_alloc_209()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_211(
    self_: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut n: usize,
) -> Ptr<(Value<i32>, Value<i32>)> {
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
            throwing___throw_bad_alloc_209()
        };
    }
    return <CxxAllocator<(Value<i32>, Value<i32>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing_allocator_allocate_212(
    self_: LvalueRef<CxxAllocator<CxxVector<Graph_int__Edge>>>,
    mut n: usize,
) -> Ptr<CxxVector<Graph_int__Edge>> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_209()
        };
    }
    return <CxxAllocator<CxxVector<Graph_int__Edge>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing___throw_length_error_213(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_71(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_209() {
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
pub fn throwing___throw_bad_array_new_length_214() {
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
pub fn checked_array_size_81(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_214()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_209()
        };
    }
    return n;
}
pub fn throwing___throw_bad_variant_access_169() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_variant_access as ZeroInitialization>::zero_init());
            std_bad_variant_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing_vector_at_182(
    self_: LvalueRef<CxxVector<CxxVector<Graph_int__Edge>>>,
    mut n: usize,
) -> LvalueRef<CxxVector<Graph_int__Edge>> {
    let self_ = self_.as_pointer();
    if { n } >= { (*self_.upgrade().deref()).size() } {
        {
            temporary!(__tmp_92: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_93: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_91: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                throwing___throw_out_of_range_71(
                    temporary!(
                        __tmp_91 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = (Ptr::<i8>::from_string_literal(
                                            b"vector::_M_range_check: __n (which is ",
                                        ))
                                        .to_c_bytes();
                                        __s.extend_from_slice(
                                            &(*temporary!(
                                                __tmp_92 = Rc::new(RefCell::new(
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
                                        __tmp_93 = Rc::new(RefCell::new(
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
pub fn check_memory_of_vector_215(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_209()
        };
    }
}
pub fn check_memory_of_vector_216(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_209()
        };
    }
}
pub fn throwing_vector_construct_181(
    __return: Ptr<CxxVector<CxxVector<Graph_int__Edge>>>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Graph_int__Edge>>>>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(24usize as u64) as usize) {
        {
            throwing___throw_length_error_213(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_215(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_construct_186(
    __return: Ptr<CxxVector<i32>>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_213(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_216(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_construct_183(
    __return: Ptr<CxxVector<i32>>,
    mut n: usize,
    value: LvalueRef<Const<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let value = value.const_cast();
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_213(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_216(n) });
    CxxVector::construct(__return.clone(), (n, value.read()));
    return;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i32>)>,
        (LvalueRef<i32>, LvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
        p: Ptr<(Value<i32>, Value<i32>)>,
        __args: (LvalueRef<i32>, LvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(args_2.read())),
                Rc::new(RefCell::new(args_3.read())),
            ));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<f64>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<f64>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_Pt__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_Pt__true_ {
    type IndirectionResult = LvalueRef<Const<Pt>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pt>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_Pt__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_Pt__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    type IndirectionResult = LvalueRef<(Value<Pt>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Pt>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    type IndirectionResult = LvalueRef<Const<std_tuple_int__int__int_>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_tuple_int__int__int_>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pt {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_Pt_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_Pt_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Graph_int__Edge {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_Pt__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pt {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Graph_int__Edge {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____double___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_Pt__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Pt__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_tuple_int__int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_tuple_int__int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = in_place_index_3.with(|_| ());
    let _ = value_9.with(|_| ());
    let _ = variant_npos_90.with(|_| ());
    let _ = __trivial_91.with(|_| ());
    let _ = __copies_96.with(|_| ());
    let _ = __moves_101.with(|_| ());
    let _ = __copy_assigns_106.with(|_| ());
    let _ = __move_assigns_111.with(|_| ());
    let _ = variant_size_v_120.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_95.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_94.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_93.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_92.with(|_| ());
}
