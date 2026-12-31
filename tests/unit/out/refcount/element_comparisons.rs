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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: Ptr< i8 > , rest: RvalueRef<i32 >, ) { let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1__int_::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
field!(this, element).write({let mut __bytes = (first ).to_c_bytes(); __bytes.push(0); __bytes} ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_1__int_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__int_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } }
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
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
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
libcc2rs::shared_static!(
    pub static value_0: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >>,
) -> LvalueRef<Const<Vec<i8>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: Ptr<i8>, values_1: RvalueRef<i32>) {
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , (values_0 ).clone() , RvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(40)]
pub struct std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { #[offset(0)] #[byte_size(40)] pub __elements : std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ , }
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__swap_30_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
    }
    fn __assign_28_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            match (
                ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer(),
                ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .const_cast(),
            ) {
                (__tmp_0, __tmp_1) => {
                    __tmp_0.write(({ (*__tmp_1.upgrade().deref()).clone() }));
                }
            };
            let __rhs = (({
                __cpp2rust_element_4(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .const_cast()
            .read());
            ({
                __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __assign_moved_29_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            match (
                ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer(),
                ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer(),
            ) {
                (__tmp_2, __tmp_3) => {
                    __tmp_2.write(__tmp_3.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                }
            };
            let __rhs = (({
                __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read());
            ({
                __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __swap_30_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            swap(
                (({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
                (({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
            );
            swap(
                (({
                    __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
                (({
                    __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
            )
        };
    }
}
impl CopyAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
        >,
    ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_28_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_moved_29_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn get_5(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<Vec<i8>>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_6(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_4(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn __cpp2rust_tuple_equal_7(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ((&(*({ get_5(LvalueRef::bind((a).clone())) })
            .const_cast()
            .upgrade()
            .deref()))
            == (&(*({ get_5(LvalueRef::bind((b).clone())) })
                .const_cast()
                .upgrade()
                .deref())))
            && ({
                __cpp2rust_tuple_equal_8(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
            });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_8(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_6(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } == {
            (({ get_6(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) && ({
            __cpp2rust_tuple_equal_9(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_9(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_eq_10(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_equal_7(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn __cpp2rust_element_order_11(
    a: LvalueRef<Const<Vec<i8>>>,
    b: LvalueRef<Const<Vec<i8>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return StrongOrdering::from(
            (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_element_order_12(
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
pub fn __cpp2rust_tuple_order_13(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_element_order_11(
                    LvalueRef::bind(({ get_5(LvalueRef::bind((a).clone())) }).const_cast()),
                    LvalueRef::bind(({ get_5(LvalueRef::bind((b).clone())) }).const_cast()),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        return ({
            __cpp2rust_tuple_order_14(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_14(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_element_order_12(
                    LvalueRef::bind(({ get_6(LvalueRef::bind((a).clone())) }).const_cast()),
                    LvalueRef::bind(({ get_6(LvalueRef::bind((b).clone())) }).const_cast()),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        return ({
            __cpp2rust_tuple_order_15(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_15(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_16(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_order_13(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_21(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_17(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_22(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_18(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<Vec<i8>>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_25(
    __return: Ptr<CxxAllocator<Vec<i8>>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_26(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_27(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_28(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_29(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_30(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_31(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_32(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_33(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_34(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_35(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_36(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_swap_allocators_37(
    a: LvalueRef<CxxAllocator<Vec<i8>>>,
    b: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
pub fn __cpp2rust_swap_allocators_38(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
pub fn __cpp2rust_equal_39(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((a ).clone()) , ) } ) )) ;
    let j : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((b ).clone()) , ) } ) )) ;
    'loop_: while {
        temporary!(__tmp_4: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        }))
    } {
        if ! ( ( (&(*(( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).const_cast().upgrade().deref()) ) == (&(*(( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) } ) ).const_cast().upgrade().deref()) ) ) ) { return false ;
}
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(j .as_pointer() ) , ) ;
    }
    return {
        temporary!(__tmp_6: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_equal_41(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_8: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_42(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_eq_42(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        }))
    } {
        if !((({
            std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(i.as_pointer()))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_10: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_10 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_42(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_10.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_11 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_eq_42(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_11.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_three_way_43(
    a: LvalueRef<Const<Vec<i8>>>,
    b: LvalueRef<Const<Vec<i8>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return StrongOrdering::from(
            (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_three_way_44(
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
pub fn __cpp2rust_compare_45(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((a ).clone()) , ) } ) )) ;
    let j : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((b ).clone()) , ) } ) )) ;
    'loop_: while {
        temporary!(__tmp_12: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_12 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_12.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_13 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_13.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_three_way_43 ( LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) } ) ).const_cast() ) , )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(j .as_pointer() ) , ) ;
    }
    return if {
        temporary!(__tmp_14: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_14 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_14.as_pointer()),
            )
        })
    } {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if {
            temporary!(__tmp_15: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_15 = Rc::new(RefCell::new(
                        ({
                            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                        })
                    ))
                );
                operator_eq_40(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_15.as_pointer()),
                )
            })
        } {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
pub fn __cpp2rust_compare_46(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_16: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_16 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_42(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_16.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_17 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_eq_42(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_17.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_three_way_44(
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_list_iterator_int__true_::operator_deref(
                                LvalueRef::bind(i.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_list_iterator_int__true_::operator_deref(
                                LvalueRef::bind(j.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return if {
        temporary!(__tmp_18: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_18 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_42(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_18.as_pointer()),
            )
        })
    } {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if {
            temporary!(__tmp_19: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_19 = Rc::new(RefCell::new(
                        ({
                            std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                        })
                    ))
                );
                operator_eq_42(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_19.as_pointer()),
                )
            })
        } {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_47(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let values = values.as_pointer(); let allocator = allocator.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() ); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); ( { __cpp2rust_copied_25 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, slots_).write(other.with(|__s| __s . slots_ .clone()) ); field!(this, capacity_).write(other.with(|__s| __s . capacity_ ) ); field!(this, first_).write(other.with(|__s| __s . first_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, allocator_).write(Default::default() ); field!(other, slots_) .write( Ptr::<Ptr< Vec<i8> >>::null() ) ;
field!(other, capacity_) .write( 0_usize ) ;
field!(other, first_) .write( 0_usize ) ;
field!(other, size_) .write( 0_usize ) ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn pop_back ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . first_ ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while ( this .with(|__s| __s . size_ ) > 0_usize ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this.clone()) , ) } ) ;
} } pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
( { __cpp2rust_swap_allocators_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} fn __delete ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , slots_) ).bind_lvalue(), (field_ptr!(other , slots_) ).bind_lvalue()) ;
swap(((field_ptr!(this , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , first_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , first_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_20: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_20 = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_47 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_20.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ( this .with(|__s| __s . size_ ) < this .with(|__s| __s . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( this .with(|__s| __s . capacity_ ) == 0_usize ) { 8_usize } else { ( this .with(|__s| __s . capacity_ ) ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< Vec<i8> > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<Vec<i8>>::null()).collect::<Box<[Ptr< Vec<i8> > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < this .with(|__s| __s . size_ ) ) { 'for_body: { elem!(slots , i ) .write( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} i . prefix_inc () ;
} } this .with(|__s| __s . slots_ .clone()) .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this.clone()) , ) } ) ;
elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} pub fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( assigned < this .with(|__s| __s . size_ ) ) ) && ( ! ( ( { operator_eq_40 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) ) { match ((( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , assigned , ) } ) ).as_pointer() , (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ,) { (__tmp_21, __tmp_22,) => { {__tmp_21 .write( ({ ((*__tmp_22.upgrade().deref()) ).clone() }) ) ;
} } } ;
assigned . prefix_inc () ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} 'loop_: while ( this .with(|__s| __s . size_ ) > assigned ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , ) } ) ;
} fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<i8> >, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __cpp2rust_new_element_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_element_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __append_70_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
first . prefix_inc () ;
} } fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_40 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . slots_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { if ( { __cpp2rust_replaces_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { __cpp2rust_copy_allocator_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn operator_eq_48(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({
            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind((a ).clone()) , )
        })
    } == {
        ({
            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind((b ).clone()) , )
        })
    }) && ({
        __cpp2rust_equal_39(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_cmp_49(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_compare_45(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_list_node_int_>) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    fn downcast(__p: Ptr<std___cpp2rust_list_link>) -> Ptr<std___cpp2rust_list_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_42(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_50(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
        {
            temporary!(__tmp_23: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_23 = Rc::new(RefCell::new(
                                    ({
                                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    ({ (*values.upgrade().deref()).begin() }),
                    ({ (*values.upgrade().deref()).end() }),
                )
            })
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        ({
            __cpp2rust_copied_26(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
        {
            temporary!(__tmp_24: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(( { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            })
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_list_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, end_).write(other.with(|__s| __s.end_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_list_link>::default());
        field!(other, end_).write(__rhs);
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind((other).clone())) });
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.end_.clone()),
                ({
                    std_list_int__std_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    pub fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut next: Ptr<std___cpp2rust_list_link> = position.__link_.with(|__s| __s.next.clone());
        ({
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                ({
                    std_list_int__std_allocator_int__::__unlink(
                        LvalueRef::bind(this.clone()),
                        (position.__link_).clone(),
                    )
                }),
            )
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (next).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_55(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while !({
            operator_eq_42(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                temporary!(__tmp_26: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_25: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (first.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_25,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __tmp_25.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_26 = Rc::new(RefCell::new(
                                    ({
                                        std_list_int__std_allocator_int__::erase_54(
                                            LvalueRef::bind(this.clone()),
                                            { (*first.borrow()).clone() },
                                        )
                                    })
                                ))
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(__v.as_pointer(), {
                (*last.borrow()).__link_.clone()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            ({
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            });
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, end_)).bind_lvalue(),
            (field_ptr!(other, end_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        ({
            __cpp2rust_swap_allocators_38(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_24(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_28(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            swap(
                (field_ptr!(this, end_)).bind_lvalue(),
                (field_ptr!(other, end_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(
                ({ std_list_int__std_allocator_int__::begin_19(LvalueRef::bind((other).clone())) }),
            ));
            'loop_: while {
                temporary!(__tmp_27: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                !({
                    temporary!(
                        __tmp_27 = Rc::new(RefCell::new(
                            ({
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                    (other).clone(),
                                ))
                            })
                        ))
                    );
                    operator_eq_50(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_27.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    ({
                        std_list_int__std_allocator_int__::push_back_45(
                            LvalueRef::bind(this.clone()),
                            RvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__false_::operator_deref(
                                        LvalueRef::bind(position.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                            ),
                        )
                    });
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.end_.clone()), next).write(this.with(|__s| __s.end_.clone()));
        field!(this.with(|__s| __s.end_.clone()), previous)
            .write(this.with(|__s| __s.end_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        field!(link.with(|__s| __s.previous.clone()), next)
            .write(link.with(|__s| __s.next.clone()));
        field!(link.with(|__s| __s.next.clone()), previous)
            .write(link.with(|__s| __s.previous.clone()));
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        });
    }
    pub fn assign_15_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(
            ({ std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone())) }),
        ));
        'loop_: while {
            temporary!(__tmp_28: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                temporary!(
                    __tmp_28 = Rc::new(RefCell::new(
                        ({
                            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                        })
                    ))
                );
                operator_eq_50(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_28.as_pointer()),
                )
            })) && (!({
                operator_eq_42(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            }))
        } {
            let __rhs = (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read());
            ({
                std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer()
            .write(__rhs);
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        if ({
            operator_eq_42(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                temporary!(__tmp_29: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_list_int__std_allocator_int__::erase_55(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(position.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_29 = Rc::new(RefCell::new(
                                        ({
                                            std_list_int__std_allocator_int__::end_22(
                                                LvalueRef::bind(this.clone()),
                                            )
                                        })
                                    ))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                })
            };
        } else {
            {
                temporary!(__tmp_30: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(( { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , )
                })
            };
        }
    }
    pub fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((first).clone()),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while !({
            operator_eq_42(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            ({
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__true_::operator_deref(
                                        LvalueRef::bind(first.as_pointer()),
                                    )
                                })
                                .const_cast(),
                            ),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_19(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_20(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.end_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_34(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            }
            ({
                __cpp2rust_copy_allocator_36(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            ({
                std_list_int__std_allocator_int__::assign_15_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , ( { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            if ({
                __cpp2rust_takes_memory_30(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_32(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                ({
                    std_list_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_51(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_list_int__std_allocator_int__::size(LvalueRef::bind((a).clone())) }) } == {
        ({ std_list_int__std_allocator_int__::size(LvalueRef::bind((b).clone())) })
    }) && ({
        __cpp2rust_equal_41(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_cmp_52(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_compare_46(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn run_53(v: ParameterObject<CxxVector<CxxVector<i32>>>) {
    let v = v.as_pointer();
    object!(x, (CxxVector<i32>), |x| CxxVector::construct(
        (x.clone()),
        (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_35: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_32 = {
                    ((match (
                        temporary!(__tmp_34, {
                            let __it = (temporary!(
                                __tmp_35 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_36 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <CxxVector<i32>>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_34.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_33, __tmp_37) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_33).clone()).bind_lvalue_const(),
                                ((__tmp_37).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_32)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_39 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_40 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_54(
                        ParameterObject::bind(__tmp_39.as_pointer()),
                        ParameterObject::bind(__tmp_40.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_31, mut __tmp_38) => {
                __tmp_31.with_mut(|__v: &mut Stream| __v.put((__tmp_38)));
            }
        }
    };
    {
        temporary!(__tmp_45: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_42 = {
                    ((match (
                        temporary!(__tmp_44, {
                            let __it = (temporary!(
                                __tmp_45 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_46 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<CxxVector<i32>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_44.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_43, __tmp_47) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_43).clone()).bind_lvalue_const(),
                                ((__tmp_47).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_42)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_50,
                        ({
                            temporary!(
                                __tmp_51 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_52 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_55(
                                __tmp_50.as_pointer(),
                                ParameterObject::bind(__tmp_51.as_pointer()),
                                ParameterObject::bind(__tmp_52.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_49, __tmp_53) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_49).clone()).bind_lvalue_const(),
                            ((__tmp_53).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_41, mut __tmp_48) => {
                __tmp_41.with_mut(|__v: &mut Stream| __v.put((__tmp_48)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_57 = {
                        (is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_57)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_56, mut __tmp_58) => {
                    __tmp_56.with_mut(|__v: &mut Stream| __v.put((__tmp_58)));
                    (__tmp_56).clone()
                }
            },
            {
                (is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_55, mut __tmp_59) => {
                __tmp_55.with_mut(|__v: &mut Stream| __v.put((__tmp_59)));
                (__tmp_55).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_54, mut __tmp_60) => {
            __tmp_54.with_mut(|__v: &mut Stream| __v.put((__tmp_60)));
        }
    };
    {
        temporary!(__tmp_61: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_61 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_62 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<CxxVector<i32>> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_65: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_63,
                Constructor::construct(
                    (__tmp_63.as_pointer()),
                    ((temporary!(__tmp_64, {
                        let __it = (temporary!(
                            __tmp_65 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_66 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_64.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(__write, RandomAccessIterator<CxxVector<i32>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <CxxVector<i32> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_64.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_67,
                Constructor::construct(
                    (__tmp_67.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_72: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_70 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_70)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_72 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_73 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_56(
                                ParameterObject::bind(__tmp_72.as_pointer()),
                                ParameterObject::bind(__tmp_73.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_69, mut __tmp_71) => {
                        __tmp_69.with_mut(|__v: &mut Stream| __v.put((__tmp_71)));
                        (__tmp_69).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_68, mut __tmp_74) => {
                    __tmp_68.with_mut(|__v: &mut Stream| __v.put((__tmp_74)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_57(v: ParameterObject<CxxVector<CxxVector<Vec<i8>>>>) {
    let v = v.as_pointer();
    object!(x, (CxxVector<Vec<i8>>), |x| CxxVector::construct(
        (x.clone()),
        (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_79: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_84: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_76 = {
                    ((match (
                        temporary!(__tmp_78, {
                            let __it = (temporary!(
                                __tmp_79 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_80 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <CxxVector<Vec<i8>>>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_78.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_77, __tmp_81) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_77).clone()).bind_lvalue_const(),
                                ((__tmp_81).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_76)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_83 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_84 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_58(
                        ParameterObject::bind(__tmp_83.as_pointer()),
                        ParameterObject::bind(__tmp_84.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_75, mut __tmp_82) => {
                __tmp_75.with_mut(|__v: &mut Stream| __v.put((__tmp_82)));
            }
        }
    };
    {
        temporary!(__tmp_89: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_90: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_96: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_86 = {
                    ((match (
                        temporary!(__tmp_88, {
                            let __it = (temporary!(
                                __tmp_89 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_90 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<CxxVector<Vec<i8>>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_88.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_87, __tmp_91) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_87).clone()).bind_lvalue_const(),
                                ((__tmp_91).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_86)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_94,
                        ({
                            temporary!(
                                __tmp_95 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_96 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_59(
                                __tmp_94.as_pointer(),
                                ParameterObject::bind(__tmp_95.as_pointer()),
                                ParameterObject::bind(__tmp_96.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_93, __tmp_97) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_93).clone()).bind_lvalue_const(),
                            ((__tmp_97).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_85, mut __tmp_92) => {
                __tmp_85.with_mut(|__v: &mut Stream| __v.put((__tmp_92)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_101 = {
                        (is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_101)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_100, mut __tmp_102) => {
                    __tmp_100.with_mut(|__v: &mut Stream| __v.put((__tmp_102)));
                    (__tmp_100).clone()
                }
            },
            {
                (is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_99, mut __tmp_103) => {
                __tmp_99.with_mut(|__v: &mut Stream| __v.put((__tmp_103)));
                (__tmp_99).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_98, mut __tmp_104) => {
            __tmp_98.with_mut(|__v: &mut Stream| __v.put((__tmp_104)));
        }
    };
    {
        temporary!(__tmp_105: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_105 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_106 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<CxxVector<Vec<i8>>> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_109: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_110: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_111: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_107,
                Constructor::construct(
                    (__tmp_107.as_pointer()),
                    ((temporary!(__tmp_108, {
                        let __it = (temporary!(
                            __tmp_109 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_110 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_108.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(
                                __write,
                                RandomAccessIterator<CxxVector<Vec<i8>>>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <CxxVector<Vec<i8>> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_108.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_111,
                Constructor::construct(
                    (__tmp_111.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_116: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_117: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_114 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_114)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_116 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_117 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_60(
                                ParameterObject::bind(__tmp_116.as_pointer()),
                                ParameterObject::bind(__tmp_117.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_113, mut __tmp_115) => {
                        __tmp_113.with_mut(|__v: &mut Stream| __v.put((__tmp_115)));
                        (__tmp_113).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_112, mut __tmp_118) => {
                    __tmp_112.with_mut(|__v: &mut Stream| __v.put((__tmp_118)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_61(v: ParameterObject<CxxVector<(Value<Vec<i8>>, Value<i32>)>>) {
    let v = v.as_pointer();
    object!(x, ((Value<Vec<i8>>, Value<i32>)), |x| {
        Constructor::construct(
            (x.clone()),
            (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),),
        )
    });
    {
        temporary!(__tmp_123: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_124: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_122: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_127: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_128: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_120 = {
                    ((match (
                        temporary!(__tmp_122, {
                            let __it = (temporary!(
                                __tmp_123 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_124 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <(Value<Vec<i8>>, Value<i32>)>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_122.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_121, __tmp_125) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_121).clone()).bind_lvalue_const(),
                                ((__tmp_125).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_120)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_127 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_128 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_62(
                        ParameterObject::bind(__tmp_127.as_pointer()),
                        ParameterObject::bind(__tmp_128.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_119, mut __tmp_126) => {
                __tmp_119.with_mut(|__v: &mut Stream| __v.put((__tmp_126)));
            }
        }
    };
    {
        temporary!(__tmp_133: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_134: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_132: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_139: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_140: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_130 = {
                    ((match (
                        temporary!(__tmp_132, {
                            let __it = (temporary!(
                                __tmp_133 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_134 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_132.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_131, __tmp_135) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_131).clone()).bind_lvalue_const(),
                                ((__tmp_135).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_130)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_138,
                        ({
                            temporary!(
                                __tmp_139 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_140 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_63(
                                __tmp_138.as_pointer(),
                                ParameterObject::bind(__tmp_139.as_pointer()),
                                ParameterObject::bind(__tmp_140.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_137, __tmp_141) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_137).clone()).bind_lvalue_const(),
                            ((__tmp_141).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_129, mut __tmp_136) => {
                __tmp_129.with_mut(|__v: &mut Stream| __v.put((__tmp_136)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_145 = {
                        (LessThanComparable::is_less(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_145)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_144, mut __tmp_146) => {
                    __tmp_144.with_mut(|__v: &mut Stream| __v.put((__tmp_146)));
                    (__tmp_144).clone()
                }
            },
            {
                (!LessThanComparable::is_less(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_143, mut __tmp_147) => {
                __tmp_143.with_mut(|__v: &mut Stream| __v.put((__tmp_147)));
                (__tmp_143).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_142, mut __tmp_148) => {
            __tmp_142.with_mut(|__v: &mut Stream| __v.put((__tmp_148)));
        }
    };
    {
        temporary!(__tmp_149: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_150: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_149 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_150 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_153: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_154: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_151: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_155: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_151, Constructor::construct((__tmp_151.as_pointer()), ((temporary!(__tmp_152, {let __it = (temporary!(__tmp_153 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_154 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_152.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <(Value<Vec<i8>>, Value<i32>)  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_152.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_155, Constructor::construct((__tmp_155.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_160: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_161: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_158 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_158)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_160 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_161 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_64(
                                ParameterObject::bind(__tmp_160.as_pointer()),
                                ParameterObject::bind(__tmp_161.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_157, mut __tmp_159) => {
                        __tmp_157.with_mut(|__v: &mut Stream| __v.put((__tmp_159)));
                        (__tmp_157).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_156, mut __tmp_162) => {
                    __tmp_156.with_mut(|__v: &mut Stream| __v.put((__tmp_162)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_65(v: ParameterObject<CxxVector<(Value<i32>, Value<Vec<i8>>)>>) {
    let v = v.as_pointer();
    object!(x, ((Value<i32>, Value<Vec<i8>>)), |x| {
        Constructor::construct(
            (x.clone()),
            (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),),
        )
    });
    {
        temporary!(__tmp_167: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_168: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_166: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_171: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_172: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_164 = {
                    ((match (
                        temporary!(__tmp_166, {
                            let __it = (temporary!(
                                __tmp_167 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_168 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <(Value<i32>, Value<Vec<i8>>)>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_166.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_165, __tmp_169) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_165).clone()).bind_lvalue_const(),
                                ((__tmp_169).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_164)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_171 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_172 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_66(
                        ParameterObject::bind(__tmp_171.as_pointer()),
                        ParameterObject::bind(__tmp_172.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_163, mut __tmp_170) => {
                __tmp_163.with_mut(|__v: &mut Stream| __v.put((__tmp_170)));
            }
        }
    };
    {
        temporary!(__tmp_177: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_178: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_176: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_183: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_184: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_182: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_174 = {
                    ((match (
                        temporary!(__tmp_176, {
                            let __it = (temporary!(
                                __tmp_177 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_178 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_176.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_175, __tmp_179) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_175).clone()).bind_lvalue_const(),
                                ((__tmp_179).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_174)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_182,
                        ({
                            temporary!(
                                __tmp_183 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_184 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_67(
                                __tmp_182.as_pointer(),
                                ParameterObject::bind(__tmp_183.as_pointer()),
                                ParameterObject::bind(__tmp_184.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_181, __tmp_185) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_181).clone()).bind_lvalue_const(),
                            ((__tmp_185).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_173, mut __tmp_180) => {
                __tmp_173.with_mut(|__v: &mut Stream| __v.put((__tmp_180)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_189 = {
                        (LessThanComparable::is_less(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_189)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_188, mut __tmp_190) => {
                    __tmp_188.with_mut(|__v: &mut Stream| __v.put((__tmp_190)));
                    (__tmp_188).clone()
                }
            },
            {
                (!LessThanComparable::is_less(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_187, mut __tmp_191) => {
                __tmp_187.with_mut(|__v: &mut Stream| __v.put((__tmp_191)));
                (__tmp_187).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_186, mut __tmp_192) => {
            __tmp_186.with_mut(|__v: &mut Stream| __v.put((__tmp_192)));
        }
    };
    {
        temporary!(__tmp_193: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_194: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_193 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_194 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_197: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_198: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_196: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_195: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_199: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_195, Constructor::construct((__tmp_195.as_pointer()), ((temporary!(__tmp_196, {let __it = (temporary!(__tmp_197 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_198 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_196.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <(Value<i32>, Value<Vec<i8>>)  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_196.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_199, Constructor::construct((__tmp_199.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_204: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_205: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_202 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_202)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_204 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_205 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_68(
                                ParameterObject::bind(__tmp_204.as_pointer()),
                                ParameterObject::bind(__tmp_205.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_201, mut __tmp_203) => {
                        __tmp_201.with_mut(|__v: &mut Stream| __v.put((__tmp_203)));
                        (__tmp_201).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_200, mut __tmp_206) => {
                    __tmp_200.with_mut(|__v: &mut Stream| __v.put((__tmp_206)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_69(v: ParameterObject<CxxVector<Box<[Vec<i8>]>>>) {
    let v = v.as_pointer();
    object!(
        x,
        (Box<[Vec<i8>]>),
        |x| match (({ (*v.upgrade().deref()).element((1_usize)) }),) {
            (__tmp_207,) => {
                {
                    (x.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                    let __p: Ptr<Vec<i8>> = (x.clone()).decay();
                    for __i in 0..2 {
                        Constructor::construct(
                            __p.offset(__i),
                            ((__tmp_207.decay()).offset(__i).bind_lvalue_const(),),
                        );
                    }
                }
            }
        }
    );
    {
        temporary!(__tmp_212: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_213: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_211: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_216: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_217: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_209 = {
                    ((match (
                        temporary!(__tmp_211, {
                            let __it = (temporary!(
                                __tmp_212 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_213 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <Box<[Vec<i8>]>>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_211.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_210, __tmp_214) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_210).clone()).bind_lvalue_const(),
                                ((__tmp_214).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_209)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_216 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_217 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_70(
                        ParameterObject::bind(__tmp_216.as_pointer()),
                        ParameterObject::bind(__tmp_217.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_208, mut __tmp_215) => {
                __tmp_208.with_mut(|__v: &mut Stream| __v.put((__tmp_215)));
            }
        }
    };
    {
        temporary!(__tmp_222: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_223: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_221: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_228: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_229: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_227: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_219 = {
                    ((match (
                        temporary!(__tmp_221, {
                            let __it = (temporary!(
                                __tmp_222 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_223 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<Box<[Vec<i8>]>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_221.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_220, __tmp_224) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_220).clone()).bind_lvalue_const(),
                                ((__tmp_224).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_219)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_227,
                        ({
                            temporary!(
                                __tmp_228 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_229 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_71(
                                __tmp_227.as_pointer(),
                                ParameterObject::bind(__tmp_228.as_pointer()),
                                ParameterObject::bind(__tmp_229.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_226, __tmp_230) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_226).clone()).bind_lvalue_const(),
                            ((__tmp_230).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_218, mut __tmp_225) => {
                __tmp_218.with_mut(|__v: &mut Stream| __v.put((__tmp_225)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_234 = {
                        (is_lt(array_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_234)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_233, mut __tmp_235) => {
                    __tmp_233.with_mut(|__v: &mut Stream| __v.put((__tmp_235)));
                    (__tmp_233).clone()
                }
            },
            {
                (is_gteq(array_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_232, mut __tmp_236) => {
                __tmp_232.with_mut(|__v: &mut Stream| __v.put((__tmp_236)));
                (__tmp_232).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_231, mut __tmp_237) => {
            __tmp_231.with_mut(|__v: &mut Stream| __v.put((__tmp_237)));
        }
    };
    {
        temporary!(__tmp_238: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_239: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_238 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_239 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Box<[Vec<i8>]>> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_242: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_243: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_241: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_240: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_244: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_240,
                Constructor::construct(
                    (__tmp_240.as_pointer()),
                    ((temporary!(__tmp_241, {
                        let __it = (temporary!(
                            __tmp_242 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_243 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_241.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(__write, RandomAccessIterator<Box<[Vec<i8>]>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <Box<[Vec<i8>]> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_241.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_244,
                Constructor::construct(
                    (__tmp_244.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_249: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_250: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_247 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_247)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_249 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_250 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_72(
                                ParameterObject::bind(__tmp_249.as_pointer()),
                                ParameterObject::bind(__tmp_250.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_246, mut __tmp_248) => {
                        __tmp_246.with_mut(|__v: &mut Stream| __v.put((__tmp_248)));
                        (__tmp_246).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_245, mut __tmp_251) => {
                    __tmp_245.with_mut(|__v: &mut Stream| __v.put((__tmp_251)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_73(v: ParameterObject<CxxVector<Box<[i32]>>>) {
    let v = v.as_pointer();
    object!(
        x,
        (Box<[i32]>),
        |x| match (({ (*v.upgrade().deref()).element((1_usize)) }),) {
            (__tmp_252,) => {
                {
                    (x.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                    let __p: Ptr<i32> = (x.clone()).decay();
                    for __i in 0..2 {
                        Constructor::construct(
                            __p.offset(__i),
                            ((__tmp_252.decay()).offset(__i).bind_lvalue_const(),),
                        );
                    }
                }
            }
        }
    );
    {
        temporary!(__tmp_257: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_258: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_256: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_261: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_262: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_254 = {
                    ((match (
                        temporary!(__tmp_256, {
                            let __it = (temporary!(
                                __tmp_257 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_258 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value =
                                <Box<[i32]>>::reference_from((x.as_pointer()).bind_lvalue_const());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_256.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_255, __tmp_259) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_255).clone()).bind_lvalue_const(),
                                ((__tmp_259).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_254)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_261 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_262 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_74(
                        ParameterObject::bind(__tmp_261.as_pointer()),
                        ParameterObject::bind(__tmp_262.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_253, mut __tmp_260) => {
                __tmp_253.with_mut(|__v: &mut Stream| __v.put((__tmp_260)));
            }
        }
    };
    {
        temporary!(__tmp_267: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_268: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_266: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_273: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_274: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_272: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_264 = {
                    ((match (
                        temporary!(__tmp_266, {
                            let __it = (temporary!(
                                __tmp_267 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_268 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<Box<[i32]>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_266.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_265, __tmp_269) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_265).clone()).bind_lvalue_const(),
                                ((__tmp_269).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_264)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_272,
                        ({
                            temporary!(
                                __tmp_273 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_274 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_75(
                                __tmp_272.as_pointer(),
                                ParameterObject::bind(__tmp_273.as_pointer()),
                                ParameterObject::bind(__tmp_274.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_271, __tmp_275) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_271).clone()).bind_lvalue_const(),
                            ((__tmp_275).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_263, mut __tmp_270) => {
                __tmp_263.with_mut(|__v: &mut Stream| __v.put((__tmp_270)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_279 = {
                        (is_lt(array_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_279)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_278, mut __tmp_280) => {
                    __tmp_278.with_mut(|__v: &mut Stream| __v.put((__tmp_280)));
                    (__tmp_278).clone()
                }
            },
            {
                (is_gteq(array_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_277, mut __tmp_281) => {
                __tmp_277.with_mut(|__v: &mut Stream| __v.put((__tmp_281)));
                (__tmp_277).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_276, mut __tmp_282) => {
            __tmp_276.with_mut(|__v: &mut Stream| __v.put((__tmp_282)));
        }
    };
    {
        temporary!(__tmp_283: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_284: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_283 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_284 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Box<[i32]>> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_287: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_288: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_286: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_285: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_289: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_285,
                Constructor::construct(
                    (__tmp_285.as_pointer()),
                    ((temporary!(__tmp_286, {
                        let __it = (temporary!(
                            __tmp_287 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_288 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_286.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(__write, RandomAccessIterator<Box<[i32]>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <Box<[i32]> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_286.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_289,
                Constructor::construct(
                    (__tmp_289.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_294: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_295: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_292 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_292)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_294 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_295 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_76(
                                ParameterObject::bind(__tmp_294.as_pointer()),
                                ParameterObject::bind(__tmp_295.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_291, mut __tmp_293) => {
                        __tmp_291.with_mut(|__v: &mut Stream| __v.put((__tmp_293)));
                        (__tmp_291).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_290, mut __tmp_296) => {
                    __tmp_290.with_mut(|__v: &mut Stream| __v.put((__tmp_296)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_77(
    v: ParameterObject<
        CxxVector<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) {
    let v = v.as_pointer();
    let x: Value<
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
    > = Rc::new(RefCell::new(
        (*({ (*v.upgrade().deref()).element((1_usize)) })
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_x = DestroyGuard::new(&x);
    {
        temporary!(__tmp_301: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_302: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_300: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_305: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_306: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_298 = {
                    ((match (
                        temporary!(__tmp_300, {
                            let __it = (temporary!(
                                __tmp_301 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_302 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >::reference_from((x .as_pointer() ).bind_lvalue_const());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_300.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_299, __tmp_303) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_299).clone()).bind_lvalue_const(),
                                ((__tmp_303).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_298)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_305 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_306 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_78(
                        ParameterObject::bind(__tmp_305.as_pointer()),
                        ParameterObject::bind(__tmp_306.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_297, mut __tmp_304) => {
                __tmp_297.with_mut(|__v: &mut Stream| __v.put((__tmp_304)));
            }
        }
    };
    {
        temporary!(__tmp_311: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_312: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_310: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_317: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_318: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_316: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_308 = {
                    ((match (
                        temporary!(__tmp_310, {
                            let __it = (temporary!(
                                __tmp_311 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_312 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) ));
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_310.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_309, __tmp_313) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_309).clone()).bind_lvalue_const(),
                                ((__tmp_313).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_308)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_316,
                        ({
                            temporary!(
                                __tmp_317 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_318 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_79(
                                __tmp_316.as_pointer(),
                                ParameterObject::bind(__tmp_317.as_pointer()),
                                ParameterObject::bind(__tmp_318.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_315, __tmp_319) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_315).clone()).bind_lvalue_const(),
                            ((__tmp_319).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_307, mut __tmp_314) => {
                __tmp_307.with_mut(|__v: &mut Stream| __v.put((__tmp_314)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_323 = {
                        (libcc2rs::is_lt(
                            ({
                                operator_cmp_16(
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((0_usize)) }),
                                    ),
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((1_usize)) }),
                                    ),
                                )
                            }),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_323)));
                    libcc2rs::cout()
                },
                {
                    ({
                        operator_eq_10(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_322, mut __tmp_324) => {
                    __tmp_322.with_mut(|__v: &mut Stream| __v.put((__tmp_324)));
                    (__tmp_322).clone()
                }
            },
            {
                (libcc2rs::is_gteq(
                    ({
                        operator_cmp_16(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_321, mut __tmp_325) => {
                __tmp_321.with_mut(|__v: &mut Stream| __v.put((__tmp_325)));
                (__tmp_321).clone()
            }
        },
        {
            ({
                operator_eq_10(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                )
            })
        },
    ) {
        (__tmp_320, mut __tmp_326) => {
            __tmp_320.with_mut(|__v: &mut Stream| __v.put((__tmp_326)));
        }
    };
    {
        temporary!(__tmp_327: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_328: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_327 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_328 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            > {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_331: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_332: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_330: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_329: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_333: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_329, Constructor::construct((__tmp_329.as_pointer()), ((temporary!(__tmp_330, {let __it = (temporary!(__tmp_331 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_332 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_330.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_330.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_333, Constructor::construct((__tmp_333.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_338: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_339: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_336 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_336)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_338 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_339 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_80(
                                ParameterObject::bind(__tmp_338.as_pointer()),
                                ParameterObject::bind(__tmp_339.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_335, mut __tmp_337) => {
                        __tmp_335.with_mut(|__v: &mut Stream| __v.put((__tmp_337)));
                        (__tmp_335).clone()
                    }
                },
                {
                    ({
                        operator_eq_10(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element((0_usize)) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element((1_usize)) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_334, mut __tmp_340) => {
                    __tmp_334.with_mut(|__v: &mut Stream| __v.put((__tmp_340)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_81(
    v : ParameterObject<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let v = v.as_pointer();
    object!(x, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(LvalueRef::bind(({ ((*v.upgrade().deref()) ).element((1_usize )) }) )));
    {
        temporary!(__tmp_345: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_346: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_344: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_349: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_350: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_342 = {
                    ((match (
                        temporary!(__tmp_344, {
                            let __it = (temporary!(
                                __tmp_345 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_346 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::reference_from((x .as_pointer() ).bind_lvalue_const());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_344.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_343, __tmp_347) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_343).clone()).bind_lvalue_const(),
                                ((__tmp_347).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_342)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_349 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_350 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_82(
                        ParameterObject::bind(__tmp_349.as_pointer()),
                        ParameterObject::bind(__tmp_350.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_341, mut __tmp_348) => {
                __tmp_341.with_mut(|__v: &mut Stream| __v.put((__tmp_348)));
            }
        }
    };
    {
        temporary!(__tmp_355: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_356: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_354: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_361: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_362: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_360: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_352 = {
                    ((match (
                        temporary!(__tmp_354, {
                            let __it = (temporary!(
                                __tmp_355 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_356 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) ));
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_354.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_353, __tmp_357) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_353).clone()).bind_lvalue_const(),
                                ((__tmp_357).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_352)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_360,
                        ({
                            temporary!(
                                __tmp_361 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_362 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_83(
                                __tmp_360.as_pointer(),
                                ParameterObject::bind(__tmp_361.as_pointer()),
                                ParameterObject::bind(__tmp_362.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_359, __tmp_363) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_359).clone()).bind_lvalue_const(),
                            ((__tmp_363).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_351, mut __tmp_358) => {
                __tmp_351.with_mut(|__v: &mut Stream| __v.put((__tmp_358)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_367 = {
                        (libcc2rs::is_lt(
                            ({
                                operator_cmp_49(
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((0_usize)) }),
                                    ),
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((1_usize)) }),
                                    ),
                                )
                            }),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_367)));
                    libcc2rs::cout()
                },
                {
                    ({
                        operator_eq_48(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_366, mut __tmp_368) => {
                    __tmp_366.with_mut(|__v: &mut Stream| __v.put((__tmp_368)));
                    (__tmp_366).clone()
                }
            },
            {
                (libcc2rs::is_gteq(
                    ({
                        operator_cmp_49(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_365, mut __tmp_369) => {
                __tmp_365.with_mut(|__v: &mut Stream| __v.put((__tmp_369)));
                (__tmp_365).clone()
            }
        },
        {
            ({
                operator_eq_48(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                )
            })
        },
    ) {
        (__tmp_364, mut __tmp_370) => {
            __tmp_364.with_mut(|__v: &mut Stream| __v.put((__tmp_370)));
        }
    };
    {
        temporary!(__tmp_371: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_372: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_371 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_372 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let __index: Value<isize> = Rc::new(RefCell::new(__i)); Subscripting::subscripting( __first.as_pointer().bind_lvalue_const(), __index.as_pointer().bind_lvalue_const(), ).as_pointer() };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_375: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_376: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_374: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_373: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_377: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_373, Constructor::construct((__tmp_373.as_pointer()), ((temporary!(__tmp_374, {let __it = (temporary!(__tmp_375 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_376 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_374.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_374.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_377, Constructor::construct((__tmp_377.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_382: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_383: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_380 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_380)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_382 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_383 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_84(
                                ParameterObject::bind(__tmp_382.as_pointer()),
                                ParameterObject::bind(__tmp_383.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_379, mut __tmp_381) => {
                        __tmp_379.with_mut(|__v: &mut Stream| __v.put((__tmp_381)));
                        (__tmp_379).clone()
                    }
                },
                {
                    ({
                        operator_eq_48(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element((0_usize)) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element((1_usize)) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_378, mut __tmp_384) => {
                    __tmp_378.with_mut(|__v: &mut Stream| __v.put((__tmp_384)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_85(v: ParameterObject<CxxVector<std_list_int__std_allocator_int__>>) {
    let v = v.as_pointer();
    object!(
        x,
        std_list_int__std_allocator_int__::constructor_7(LvalueRef::bind(
            ({ (*v.upgrade().deref()).element((1_usize)) })
        ))
    );
    {
        temporary!(__tmp_389: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_390: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_388: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_393: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_394: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_386 = {
                    ((match (
                        temporary!(__tmp_388, {
                            let __it = (temporary!(
                                __tmp_389 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_390 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <std_list_int__std_allocator_int__>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_388.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_387, __tmp_391) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_387).clone()).bind_lvalue_const(),
                                ((__tmp_391).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_386)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_393 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_394 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_86(
                        ParameterObject::bind(__tmp_393.as_pointer()),
                        ParameterObject::bind(__tmp_394.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_385, mut __tmp_392) => {
                __tmp_385.with_mut(|__v: &mut Stream| __v.put((__tmp_392)));
            }
        }
    };
    {
        temporary!(__tmp_399: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_400: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_398: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_405: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_406: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_404: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_396 = {
                    ((match (
                        temporary!(__tmp_398, {
                            let __it = (temporary!(
                                __tmp_399 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_400 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<std_list_int__std_allocator_int__>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_398.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_397, __tmp_401) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_397).clone()).bind_lvalue_const(),
                                ((__tmp_401).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_396)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_404,
                        ({
                            temporary!(
                                __tmp_405 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_406 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_87(
                                __tmp_404.as_pointer(),
                                ParameterObject::bind(__tmp_405.as_pointer()),
                                ParameterObject::bind(__tmp_406.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_403, __tmp_407) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_403).clone()).bind_lvalue_const(),
                            ((__tmp_407).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_395, mut __tmp_402) => {
                __tmp_395.with_mut(|__v: &mut Stream| __v.put((__tmp_402)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_411 = {
                        (libcc2rs::is_lt(
                            ({
                                operator_cmp_52(
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((0_usize)) }),
                                    ),
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((1_usize)) }),
                                    ),
                                )
                            }),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_411)));
                    libcc2rs::cout()
                },
                {
                    ({
                        operator_eq_51(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_410, mut __tmp_412) => {
                    __tmp_410.with_mut(|__v: &mut Stream| __v.put((__tmp_412)));
                    (__tmp_410).clone()
                }
            },
            {
                (libcc2rs::is_gteq(
                    ({
                        operator_cmp_52(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_409, mut __tmp_413) => {
                __tmp_409.with_mut(|__v: &mut Stream| __v.put((__tmp_413)));
                (__tmp_409).clone()
            }
        },
        {
            ({
                operator_eq_51(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                )
            })
        },
    ) {
        (__tmp_408, mut __tmp_414) => {
            __tmp_408.with_mut(|__v: &mut Stream| __v.put((__tmp_414)));
        }
    };
    {
        temporary!(__tmp_415: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_416: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_415 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_416 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<std_list_int__std_allocator_int__> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_419: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_420: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_418: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_417: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_421: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_417, Constructor::construct((__tmp_417.as_pointer()), ((temporary!(__tmp_418, {let __it = (temporary!(__tmp_419 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_420 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_418.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_list_int__std_allocator_int__> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <std_list_int__std_allocator_int__  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_418.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_421, Constructor::construct((__tmp_421.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_426: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_427: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_424 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_424)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_426 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_427 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_88(
                                ParameterObject::bind(__tmp_426.as_pointer()),
                                ParameterObject::bind(__tmp_427.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_423, mut __tmp_425) => {
                        __tmp_423.with_mut(|__v: &mut Stream| __v.put((__tmp_425)));
                        (__tmp_423).clone()
                    }
                },
                {
                    ({
                        operator_eq_51(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element((0_usize)) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element((1_usize)) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_422, mut __tmp_428) => {
                    __tmp_422.with_mut(|__v: &mut Stream| __v.put((__tmp_428)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_89(v: ParameterObject<CxxVector<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>) {
    let v = v.as_pointer();
    object!(x, (CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>), |x| {
        CxxVector::construct(
            (x.clone()),
            (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),),
        )
    });
    {
        temporary!(__tmp_433: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_434: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_432: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_437: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_438: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_430 = {
                    ((match (
                        temporary!(__tmp_432, {
                            let __it = (temporary!(
                                __tmp_433 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_434 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value =
                                <CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>::reference_from(
                                    (x.as_pointer()).bind_lvalue_const(),
                                );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_432.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_431, __tmp_435) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_431).clone()).bind_lvalue_const(),
                                ((__tmp_435).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_430)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_437 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_438 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_90(
                        ParameterObject::bind(__tmp_437.as_pointer()),
                        ParameterObject::bind(__tmp_438.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_429, mut __tmp_436) => {
                __tmp_429.with_mut(|__v: &mut Stream| __v.put((__tmp_436)));
            }
        }
    };
    {
        temporary!(__tmp_443: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_444: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_442: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_449: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_450: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_448: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_440 = {
                    ((match (
                        temporary!(__tmp_442, {
                            let __it = (temporary!(
                                __tmp_443 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_444 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_442.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_441, __tmp_445) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_441).clone()).bind_lvalue_const(),
                                ((__tmp_445).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_440)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_448,
                        ({
                            temporary!(
                                __tmp_449 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_450 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_91(
                                __tmp_448.as_pointer(),
                                ParameterObject::bind(__tmp_449.as_pointer()),
                                ParameterObject::bind(__tmp_450.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_447, __tmp_451) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_447).clone()).bind_lvalue_const(),
                            ((__tmp_451).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_439, mut __tmp_446) => {
                __tmp_439.with_mut(|__v: &mut Stream| __v.put((__tmp_446)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_455 = {
                        (is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_455)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_454, mut __tmp_456) => {
                    __tmp_454.with_mut(|__v: &mut Stream| __v.put((__tmp_456)));
                    (__tmp_454).clone()
                }
            },
            {
                (is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_453, mut __tmp_457) => {
                __tmp_453.with_mut(|__v: &mut Stream| __v.put((__tmp_457)));
                (__tmp_453).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_452, mut __tmp_458) => {
            __tmp_452.with_mut(|__v: &mut Stream| __v.put((__tmp_458)));
        }
    };
    {
        temporary!(__tmp_459: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_460: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_459 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_460 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_463: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_464: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_462: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_461: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_465: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_461, Constructor::construct((__tmp_461.as_pointer()), ((temporary!(__tmp_462, {let __it = (temporary!(__tmp_463 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_464 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_462.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_462.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_465, Constructor::construct((__tmp_465.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_470: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_471: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_468 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_468)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_470 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_471 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_92(
                                ParameterObject::bind(__tmp_470.as_pointer()),
                                ParameterObject::bind(__tmp_471.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_467, mut __tmp_469) => {
                        __tmp_467.with_mut(|__v: &mut Stream| __v.put((__tmp_469)));
                        (__tmp_467).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_466, mut __tmp_472) => {
                    __tmp_466.with_mut(|__v: &mut Stream| __v.put((__tmp_472)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_474: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_473: Value<CxxVector<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_473,
                CxxVector::construct(
                    (__tmp_473.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_474, {
                            CxxVector::construct(
                                (__tmp_474.as_pointer().decay().offset(0)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([3, 1])))).decay()),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_474.as_pointer().decay().offset(1)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([2])))).decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_474.as_pointer().decay().offset(2)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([3, 1])))).decay()),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct((__tmp_474.as_pointer().decay().offset(3)), ());
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_53(ParameterObject::bind(__tmp_473.as_pointer()))
        })
    };
    {
        temporary!(__tmp_477: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_478: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_479: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_480: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_476: Value<Box<[ CxxVector<Vec<i8>> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_475: Value<CxxVector<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_475,
                CxxVector::construct(
                    (__tmp_475.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_476, {
                            CxxVector::construct(
                                (__tmp_476.as_pointer().decay().offset(0)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_477 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_476.as_pointer().decay().offset(1)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_478 = Rc::new(RefCell::new(Box::<[_]>::from([
                                            {
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"a"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            },
                                            {
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"c"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            },
                                        ])))
                                    )
                                    .decay()),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_476.as_pointer().decay().offset(2)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_479 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_476.as_pointer().decay().offset(3)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_480 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_57(ParameterObject::bind(__tmp_475.as_pointer()))
        })
    };
    {
        temporary!(__tmp_482: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_481: Value<CxxVector<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_481,
                CxxVector::construct(
                    (__tmp_481.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_482 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    )),
                                    Rc::new(RefCell::new((1)))
                                ),
                                (
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    )),
                                    Rc::new(RefCell::new((9)))
                                ),
                                (
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    )),
                                    Rc::new(RefCell::new((1)))
                                ),
                                (
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    )),
                                    Rc::new(RefCell::new((2)))
                                ),
                            ])))
                        )
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_61(ParameterObject::bind(__tmp_481.as_pointer()))
        })
    };
    {
        temporary!(__tmp_484: Value<Box<[ (Value<i32>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_483: Value<CxxVector<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_483,
                CxxVector::construct(
                    (__tmp_483.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_484 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (
                                    Rc::new(RefCell::new((2))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                                (
                                    Rc::new(RefCell::new((1))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                                (
                                    Rc::new(RefCell::new((2))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                                (
                                    Rc::new(RefCell::new((1))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                            ])))
                        )
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_65(ParameterObject::bind(__tmp_483.as_pointer()))
        })
    };
    {
        temporary!(__tmp_486: Value<Box<[ Box<[Vec<i8>]> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_485: Value<CxxVector<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_485,
                CxxVector::construct(
                    (__tmp_485.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_486 = Rc::new(RefCell::new(Box::<[_]>::from([
                                Box::<[Vec<i8>]>::from(
                                    ([
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                    ])
                                ),
                                Box::<[Vec<i8>]>::from(
                                    ([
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
                                    ])
                                ),
                                Box::<[Vec<i8>]>::from(
                                    ([
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                    ])
                                ),
                                Box::<[Vec<i8>]>::from(
                                    ([
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                    ])
                                ),
                            ])))
                        )
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_69(ParameterObject::bind(__tmp_485.as_pointer()))
        })
    };
    {
        temporary!(__tmp_487: Value<CxxVector<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_487,
                CxxVector::construct(
                    (__tmp_487.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([
                            Box::<[i32]>::from(([2, 1,])),
                            Box::<[i32]>::from(([1, 2,])),
                            Box::<[i32]>::from(([2, 1,])),
                            Box::<[i32]>::from(([0, 5,])),
                        ]))))
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_73(ParameterObject::bind(__tmp_487.as_pointer()))
        })
    };
    {
        temporary!(__tmp_490: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_491: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_492: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_493: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_489: Value<Box<[ std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_488: Value<CxxVector<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_488, CxxVector::construct((__tmp_488.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_489, { std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_489.as_pointer().decay().offset(0), Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef::bind(temporary!(__tmp_490 = Rc::new(RefCell::new(1 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_489.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"a" ) , RvalueRef::bind(temporary!(__tmp_491 = Rc::new(RefCell::new(9 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_489.as_pointer().decay().offset(2), Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef::bind(temporary!(__tmp_492 = Rc::new(RefCell::new(1 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_489.as_pointer().decay().offset(3), Ptr::<i8 >::from_string_literal(b"a" ) , RvalueRef::bind(temporary!(__tmp_493 = Rc::new(RefCell::new(2 ))) )) ;
} ).decay() ), 4) ))).as_pointer()).bind_parameter_object(),)) );
            run_77(ParameterObject::bind(__tmp_488.as_pointer()))
        })
    };
    {
        temporary!(__tmp_497: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_496: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_498: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_500: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_499: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_501: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_503: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_502: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_504: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_506: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_505: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_507: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_495: Value<Box<[ std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_494: Value<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_494, CxxVector::construct((__tmp_494.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_495, { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_495.as_pointer().decay().offset(0), ParameterObject::bind(temporary!(__tmp_496 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_497 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 1) )))) , LvalueRef::bind(temporary!(__tmp_498 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_495.as_pointer().decay().offset(1), ParameterObject::bind(temporary!(__tmp_499 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_500 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 2) )))) , LvalueRef::bind(temporary!(__tmp_501 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_495.as_pointer().decay().offset(2), ParameterObject::bind(temporary!(__tmp_502 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_503 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 1) )))) , LvalueRef::bind(temporary!(__tmp_504 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_495.as_pointer().decay().offset(3), ParameterObject::bind(temporary!(__tmp_505 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_506 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 1) )))) , LvalueRef::bind(temporary!(__tmp_507 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
} ).decay() ), 4) ))).as_pointer()).bind_parameter_object(),)) );
            run_81(ParameterObject::bind(__tmp_494.as_pointer()))
        })
    };
    {
        temporary!(__tmp_511: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_510: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_512: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_514: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_513: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_515: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_517: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_516: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_518: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_509: Value<Box<[ std_list_int__std_allocator_int__ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_508: Value<CxxVector<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_508,
                CxxVector::construct(
                    (__tmp_508.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_509, {
                            std_list_int__std_allocator_int__::constructor_6(
                                __tmp_509.as_pointer().decay().offset(0),
                                ParameterObject::bind(temporary!(
                                    __tmp_510 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_511 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([3, 1,])))
                                        )
                                        .decay()),
                                        2
                                    )))
                                )),
                                LvalueRef::bind(temporary!(
                                    __tmp_512 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                __tmp_509.as_pointer().decay().offset(1),
                                ParameterObject::bind(temporary!(
                                    __tmp_513 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_514 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([2,])))
                                        )
                                        .decay()),
                                        1
                                    )))
                                )),
                                LvalueRef::bind(temporary!(
                                    __tmp_515 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                __tmp_509.as_pointer().decay().offset(2),
                                ParameterObject::bind(temporary!(
                                    __tmp_516 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_517 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([3, 1,])))
                                        )
                                        .decay()),
                                        2
                                    )))
                                )),
                                LvalueRef::bind(temporary!(
                                    __tmp_518 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_1(
                                __tmp_509.as_pointer().decay().offset(3),
                            );
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_85(ParameterObject::bind(__tmp_508.as_pointer()))
        })
    };
    {
        temporary!(__tmp_521: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_522: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_523: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_520: Value<Box<[ CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_519: Value<CxxVector<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_519,
                CxxVector::construct(
                    (__tmp_519.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_520, {
                            CxxVector::construct(
                                (__tmp_520.as_pointer().decay().offset(0)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_521 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"b"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            )),
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"c"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            ))
                                        ),])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_520.as_pointer().decay().offset(1)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_522 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"a"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            )),
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"c"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            ))
                                        ),])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_520.as_pointer().decay().offset(2)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_523 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"b"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            )),
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"c"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            ))
                                        ),])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct((__tmp_520.as_pointer().decay().offset(3)), ());
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_89(ParameterObject::bind(__tmp_519.as_pointer()))
        })
    };
    0
}
pub fn advance_by_93(
    it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_94(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_95(
    it: LvalueRef<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_96(
    it: LvalueRef<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_97(
    it: LvalueRef<RandomAccessIterator<Box<[Vec<i8>]>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_98(
    it: LvalueRef<RandomAccessIterator<Box<[i32]>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_99(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_100(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_101(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_102(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_103(it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_93(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_104(it: LvalueRef<RandomAccessIterator<CxxVector<Vec<i8>>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_94(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_105(it: LvalueRef<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_95(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_106(it: LvalueRef<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_96(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_107(it: LvalueRef<RandomAccessIterator<Box<[Vec<i8>]>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_97(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_108(it: LvalueRef<RandomAccessIterator<Box<[i32]>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_98(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_109(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_99(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_110(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_100(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_111(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_101(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_112(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_102(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn distance_between_113(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_114(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_115(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_116(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_117(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_118(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_119(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_120(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_121(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_122(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_123(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_524: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_525: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_524,
                Constructor::construct(
                    (__tmp_524.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_525,
                Constructor::construct(
                    (__tmp_525.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_113(
                ParameterObject::bind(__tmp_524.as_pointer()),
                ParameterObject::bind(__tmp_525.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_124(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_526: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_527: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_526,
                Constructor::construct(
                    (__tmp_526.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_527,
                Constructor::construct(
                    (__tmp_527.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_114(
                ParameterObject::bind(__tmp_526.as_pointer()),
                ParameterObject::bind(__tmp_527.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_125(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_528: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_529: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_528,
                Constructor::construct(
                    (__tmp_528.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_529,
                Constructor::construct(
                    (__tmp_529.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_115(
                ParameterObject::bind(__tmp_528.as_pointer()),
                ParameterObject::bind(__tmp_529.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_126(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_530: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_531: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_530,
                Constructor::construct(
                    (__tmp_530.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_531,
                Constructor::construct(
                    (__tmp_531.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_116(
                ParameterObject::bind(__tmp_530.as_pointer()),
                ParameterObject::bind(__tmp_531.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_127(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_532: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_533: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_532,
                Constructor::construct(
                    (__tmp_532.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_533,
                Constructor::construct(
                    (__tmp_533.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_117(
                ParameterObject::bind(__tmp_532.as_pointer()),
                ParameterObject::bind(__tmp_533.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_128(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_534: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_535: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_534,
                Constructor::construct(
                    (__tmp_534.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_535,
                Constructor::construct(
                    (__tmp_535.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_118(
                ParameterObject::bind(__tmp_534.as_pointer()),
                ParameterObject::bind(__tmp_535.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_129(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_536: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_537: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_536,
                Constructor::construct(
                    (__tmp_536.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_537,
                Constructor::construct(
                    (__tmp_537.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_119(
                ParameterObject::bind(__tmp_536.as_pointer()),
                ParameterObject::bind(__tmp_537.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_130(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_538: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_539: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_538,
                Constructor::construct(
                    (__tmp_538.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_539,
                Constructor::construct(
                    (__tmp_539.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_120(
                ParameterObject::bind(__tmp_538.as_pointer()),
                ParameterObject::bind(__tmp_539.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_131(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_540: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_541: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_540,
                Constructor::construct(
                    (__tmp_540.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_541,
                Constructor::construct(
                    (__tmp_541.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_121(
                ParameterObject::bind(__tmp_540.as_pointer()),
                ParameterObject::bind(__tmp_541.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_132(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_542: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_543: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_542,
                Constructor::construct(
                    (__tmp_542.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_543,
                Constructor::construct(
                    (__tmp_543.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_122(
                ParameterObject::bind(__tmp_542.as_pointer()),
                ParameterObject::bind(__tmp_543.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn count_54(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_58(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_62(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_66(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_70(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_74(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_78(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                operator_eq_10(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_82(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                operator_eq_48(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_86(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                operator_eq_51(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_90(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn lower_bound_133(
    __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_544: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_545: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_544,
                Constructor::construct(
                    (__tmp_544.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_545,
                Constructor::construct(
                    (__tmp_545.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_123(
                ParameterObject::bind(__tmp_544.as_pointer()),
                ParameterObject::bind(__tmp_545.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<CxxVector<i32>>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_103(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_134(
    __return: Ptr<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_546: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_547: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_546,
                Constructor::construct(
                    (__tmp_546.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_547,
                Constructor::construct(
                    (__tmp_547.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_124(
                ParameterObject::bind(__tmp_546.as_pointer()),
                ParameterObject::bind(__tmp_547.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<CxxVector<Vec<i8>>>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_104(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_135(
    __return: Ptr<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_548: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_549: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_548,
                Constructor::construct(
                    (__tmp_548.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_549,
                Constructor::construct(
                    (__tmp_549.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_125(
                ParameterObject::bind(__tmp_548.as_pointer()),
                ParameterObject::bind(__tmp_549.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_105(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if LessThanComparable::is_less(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_136(
    __return: Ptr<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_550: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_551: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_550,
                Constructor::construct(
                    (__tmp_550.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_551,
                Constructor::construct(
                    (__tmp_551.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_126(
                ParameterObject::bind(__tmp_550.as_pointer()),
                ParameterObject::bind(__tmp_551.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_106(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if LessThanComparable::is_less(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_137(
    __return: Ptr<RandomAccessIterator<Box<[Vec<i8>]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_552: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_553: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_552,
                Constructor::construct(
                    (__tmp_552.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_553,
                Constructor::construct(
                    (__tmp_553.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_127(
                ParameterObject::bind(__tmp_552.as_pointer()),
                ParameterObject::bind(__tmp_553.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<Box<[Vec<i8>]>>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_107(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(array_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_138(
    __return: Ptr<RandomAccessIterator<Box<[i32]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_554: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_555: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_554,
                Constructor::construct(
                    (__tmp_554.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_555,
                Constructor::construct(
                    (__tmp_555.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_128(
                ParameterObject::bind(__tmp_554.as_pointer()),
                ParameterObject::bind(__tmp_555.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<Box<[i32]>>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_108(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(array_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_139(
    __return: Ptr<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_556: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_557: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_556,
                Constructor::construct(
                    (__tmp_556.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_557,
                Constructor::construct(
                    (__tmp_557.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_129(
                ParameterObject::bind(__tmp_556.as_pointer()),
                ParameterObject::bind(__tmp_557.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), |middle| Constructor::construct((middle.clone()), (((first ).clone()).bind_lvalue_const(),)) );
        ({ advance_109(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if libcc2rs::is_lt(
            ({
                operator_cmp_16(
                    LvalueRef::bind(
                        (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_140(
    __return: Ptr< RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_558: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_559: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_558,
                Constructor::construct(
                    (__tmp_558.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_559,
                Constructor::construct(
                    (__tmp_559.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_130(
                ParameterObject::bind(__tmp_558.as_pointer()),
                ParameterObject::bind(__tmp_559.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |middle| Constructor::construct((middle.clone()), (((first ).clone()).bind_lvalue_const(),)) );
        ({ advance_110(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if libcc2rs::is_lt(
            ({
                operator_cmp_49(
                    LvalueRef::bind(
                        (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_141(
    __return: Ptr<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_560: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_561: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_560,
                Constructor::construct(
                    (__tmp_560.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_561,
                Constructor::construct(
                    (__tmp_561.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_131(
                ParameterObject::bind(__tmp_560.as_pointer()),
                ParameterObject::bind(__tmp_561.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<std_list_int__std_allocator_int__>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_111(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if libcc2rs::is_lt(
            ({
                operator_cmp_52(
                    LvalueRef::bind(
                        (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_142(
    __return: Ptr<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_562: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_563: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_562,
                Constructor::construct(
                    (__tmp_562.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_563,
                Constructor::construct(
                    (__tmp_563.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_132(
                ParameterObject::bind(__tmp_562.as_pointer()),
                ParameterObject::bind(__tmp_563.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_112(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn binary_search_56(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<CxxVector<i32>>), |it| {
        temporary!(__tmp_564: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_565: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_564,
                Constructor::construct(
                    (__tmp_564.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_565,
                Constructor::construct(
                    (__tmp_565.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_133(
                it.clone(),
                ParameterObject::bind(__tmp_564.as_pointer()),
                ParameterObject::bind(__tmp_565.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_60(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<CxxVector<Vec<i8>>>), |it| {
        temporary!(__tmp_566: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_567: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_566,
                Constructor::construct(
                    (__tmp_566.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_567,
                Constructor::construct(
                    (__tmp_567.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_134(
                it.clone(),
                ParameterObject::bind(__tmp_566.as_pointer()),
                ParameterObject::bind(__tmp_567.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_64(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>),
        |it| {
            temporary!(__tmp_568: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_569: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_568,
                    Constructor::construct(
                        (__tmp_568.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_569,
                    Constructor::construct(
                        (__tmp_569.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_135(
                    it.clone(),
                    ParameterObject::bind(__tmp_568.as_pointer()),
                    ParameterObject::bind(__tmp_569.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(LessThanComparable::is_less(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    )));
}
pub fn binary_search_68(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>),
        |it| {
            temporary!(__tmp_570: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_571: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_570,
                    Constructor::construct(
                        (__tmp_570.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_571,
                    Constructor::construct(
                        (__tmp_571.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_136(
                    it.clone(),
                    ParameterObject::bind(__tmp_570.as_pointer()),
                    ParameterObject::bind(__tmp_571.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(LessThanComparable::is_less(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    )));
}
pub fn binary_search_72(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<Box<[Vec<i8>]>>), |it| {
        temporary!(__tmp_572: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_573: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_572,
                Constructor::construct(
                    (__tmp_572.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_573,
                Constructor::construct(
                    (__tmp_573.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_137(
                it.clone(),
                ParameterObject::bind(__tmp_572.as_pointer()),
                ParameterObject::bind(__tmp_573.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(array_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_76(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<Box<[i32]>>), |it| {
        temporary!(__tmp_574: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_575: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_574,
                Constructor::construct(
                    (__tmp_574.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_575,
                Constructor::construct(
                    (__tmp_575.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_138(
                it.clone(),
                ParameterObject::bind(__tmp_574.as_pointer()),
                ParameterObject::bind(__tmp_575.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(array_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_80(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >
        ),
        |it| {
            temporary!(__tmp_576: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_577: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_576,
                    Constructor::construct(
                        (__tmp_576.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_577,
                    Constructor::construct(
                        (__tmp_577.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_139(
                    it.clone(),
                    ParameterObject::bind(__tmp_576.as_pointer()),
                    ParameterObject::bind(__tmp_577.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            operator_cmp_16(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ),
            )
        }),
    )));
}
pub fn binary_search_84(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |it| { temporary!(__tmp_578: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_579: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_578, Constructor::construct((__tmp_578.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_579, Constructor::construct((__tmp_579.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); lower_bound_140 ( it.clone() , ParameterObject::bind(__tmp_578.as_pointer()) , ParameterObject::bind(__tmp_579.as_pointer()) , LvalueRef ::bind ( (value ).clone() ) , ) } )  });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            operator_cmp_49(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ),
            )
        }),
    )));
}
pub fn binary_search_88(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<std_list_int__std_allocator_int__>),
        |it| {
            temporary!(__tmp_580: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_581: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_580,
                    Constructor::construct(
                        (__tmp_580.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_581,
                    Constructor::construct(
                        (__tmp_581.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_141(
                    it.clone(),
                    ParameterObject::bind(__tmp_580.as_pointer()),
                    ParameterObject::bind(__tmp_581.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            operator_cmp_52(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ),
            )
        }),
    )));
}
pub fn binary_search_92(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>),
        |it| {
            temporary!(__tmp_582: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_583: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_582,
                    Constructor::construct(
                        (__tmp_582.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_583,
                    Constructor::construct(
                        (__tmp_583.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_142(
                    it.clone(),
                    ParameterObject::bind(__tmp_582.as_pointer()),
                    ParameterObject::bind(__tmp_583.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn min_element_55(
    __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<CxxVector<i32>>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_59(
    __return: Ptr<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<CxxVector<Vec<i8>>>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_63(
    __return: Ptr<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if LessThanComparable::is_less(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            ) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_67(
    __return: Ptr<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if LessThanComparable::is_less(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            ) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_71(
    __return: Ptr<RandomAccessIterator<Box<[Vec<i8>]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<Box<[Vec<i8>]>>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(array_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_75(
    __return: Ptr<RandomAccessIterator<Box<[i32]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<Box<[i32]>>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(array_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_79(
    __return: Ptr<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >
        ),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    operator_cmp_16(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }),
            ) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_83(
    __return: Ptr< RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |result| Constructor::construct((result.clone()), (((first ).clone()).bind_lvalue_const(),)) );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    operator_cmp_49(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }),
            ) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_87(
    __return: Ptr<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<std_list_int__std_allocator_int__>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    operator_cmp_52(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }),
            ) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_91(
    __return: Ptr<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_10(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_16(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_16(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ operator_eq_10(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind((assign!(lhs = rhs)).as_pointer())
    }
}
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Const<Self >>, ) { let a = a.as_pointer(); let b = b.const_cast(); __return .write ( ( { operator_eq_48 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = a.as_pointer(); let b = b.as_pointer(); __return .write ( libcc2rs::is_lt((( { operator_cmp_49 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) )) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( libcc2rs::is_lt((( { operator_cmp_49 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) )) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = a.as_pointer(); let b = b.as_pointer(); __return .write ( ( { operator_eq_48 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl AssignableFrom<LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn assign_from ( lhs: LvalueRef<Self >, rhs: LvalueRef<Self >, ) -> LvalueRef<Self > { let lhs = lhs.as_pointer(); let rhs = rhs.as_pointer(); LvalueRef ::bind ( (assign!(lhs  = rhs ) ).as_pointer() ) } }
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_51(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_52(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_52(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ operator_eq_51(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>> for std_list_int__std_allocator_int__ {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind((assign!(lhs = rhs)).as_pointer())
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(__return.clone(), LvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_list_int__std_allocator_int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_list_int__std_allocator_int__::constructor_7(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_5(__return.clone(), RvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_list_int__std_allocator_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_list_int__std_allocator_int__::constructor_9(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = value_0.with(|_| ());
}
